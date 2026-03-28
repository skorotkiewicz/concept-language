use crate::{Chord, Quality, Register, Root, Sentence, Urgency};
use hound::{WavReader, WavSpec, WavWriter};
use rustfft::{FftPlanner, num_complex::Complex};
use std::path::Path;

impl Chord {
    pub fn to_samples(&self, sample_rate: u32) -> Vec<f32> {
        let freqs = self.frequencies();
        let urgency = self.urgency;
        let beats = urgency.beats();
        let pulse_duration = 0.12_f64; // 120ms per pulse

        // Protocol Standard: every chord gets exactly 1.0s of acoustic space
        let total_duration = 1.0_f64;
        let total_samples = (sample_rate as f64 * total_duration) as usize;
        let mut buffer = vec![0.0_f32; total_samples];

        for beat_start in beats {
            let start_idx = (beat_start * sample_rate as f64) as usize;
            let end_idx =
                (start_idx + (pulse_duration * sample_rate as f64) as usize).min(total_samples);

            // Fix clippy::needless_range_loop
            for (i, sample_val) in buffer.iter_mut().enumerate().take(end_idx).skip(start_idx) {
                let t = (i - start_idx) as f64 / sample_rate as f64;
                let mut sample = 0.0_f64;
                for &f in &freqs {
                    sample += (2.0 * std::f64::consts::PI * f * t).sin();
                }
                sample /= freqs.len() as f64;

                // Fast Attack/Decay envelope
                let progress = (i - start_idx) as f64 / (end_idx - start_idx) as f64;
                let envelope = if progress < 0.1 {
                    progress / 0.1
                } else if progress > 0.9 {
                    (1.0 - progress) / 0.1
                } else {
                    1.0
                };

                *sample_val = (sample * envelope) as f32;
            }
        }
        buffer
    }
}

impl Sentence {
    pub fn to_wav<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let spec = WavSpec {
            channels: 1,
            sample_rate: 44100,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = WavWriter::create(path, spec)?;

        for chord in &self.chords {
            let samples = chord.to_samples(spec.sample_rate);
            for s in samples {
                writer.write_sample(s)?;
            }
            // Add 0.5s silence gap precisely
            let silence_samples = (spec.sample_rate as f64 * 0.5).round() as usize;
            for _ in 0..silence_samples {
                writer.write_sample(0.0_f32)?;
            }
        }
        Ok(())
    }

    pub fn from_wav<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let mut reader = WavReader::open(path)?;
        let spec = reader.spec();
        let samples: Vec<f32> = reader.samples::<f32>().map(|s| s.unwrap_or(0.0)).collect();
        let sample_rate = spec.sample_rate as f64;

        let mut chords = Vec::new();
        let slot_duration = 1.5; // 1.0s sound + 0.5s gap
        let slot_samples = (slot_duration * sample_rate) as usize;

        let mut offset = 0;
        while offset + (sample_rate as usize) <= samples.len() {
            let chunk = &samples[offset..offset + (sample_rate as usize)];

            let rms: f32 = (chunk.iter().map(|&s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
            // Fix clippy::collapsible_if
            #[allow(clippy::collapsible_if)]
            if rms > 0.01 {
                if let Some(chord) = analyze_chord(chunk, spec.sample_rate) {
                    chords.push(chord);
                }
            }

            offset += slot_samples;
        }

        Ok(Sentence::new(chords))
    }
}

fn analyze_chord(samples: &[f32], sample_rate: u32) -> Option<Chord> {
    // PULSE-LOCKED FFT: Take only the first pulse (100ms chunk) for better S/N ratio
    let pulse_duration = 0.12_f64;
    let n_samples = (pulse_duration * sample_rate as f64) as usize;
    let n = 131072; // Resolution is still high, but chunk is focused

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(n);

    let mut buffer: Vec<Complex<f64>> = samples
        .iter()
        .take(n_samples) // Focus on the first pulse
        .enumerate()
        .map(|(i, &s)| {
            let window = 0.54
                - 0.46 * (2.0 * std::f64::consts::PI * i as f64 / (n_samples - 1) as f64).cos();
            Complex::new(s as f64 * window, 0.0)
        })
        .collect();

    while buffer.len() < n {
        buffer.push(Complex::new(0.0, 0.0));
    }

    fft.process(&mut buffer);

    let spectrum: Vec<(f64, f64)> = buffer
        .iter()
        .take(n / 2)
        .enumerate()
        .map(|(i, c)| (i as f64 * sample_rate as f64 / n as f64, c.norm()))
        .collect();

    let mut best_chord = None;
    let mut max_confidence = 0.0;

    for &r in &Root::ALL {
        for &q in &Quality::ALL {
            for &reg in &Register::ALL {
                let chord = Chord::new(r, q, Urgency::Medium, reg);
                let targets = chord.frequencies();
                let mut chord_mag = 0.0;
                let mut total_error = 0.0;
                let mut matches = 0;

                for &target in &targets {
                    // Direct Spectral Search: No top-peak sorting needed
                    let bin_idx = (target * n as f64 / sample_rate as f64).round() as usize;
                    // Check bin and neighbors for cumulative energy
                    let mut peak_mag = 0.0;
                    let mut best_bin_freq = 0.0;
                    for i in (bin_idx.saturating_sub(4))..=(bin_idx + 4) {
                        if i < spectrum.len() && spectrum[i].1 > peak_mag {
                            peak_mag = spectrum[i].1;
                            best_bin_freq = spectrum[i].0;
                        }
                    }

                    if peak_mag > 0.001 {
                        let diff = (best_bin_freq - target).abs();
                        if diff < 1.0 {
                            // Precision requirement stays tight
                            chord_mag += peak_mag;
                            total_error += diff * diff;
                            matches += 1;
                        }
                    }
                }

                if matches == targets.len() {
                    let precision = 1.0 / (total_error + 0.01);
                    let confidence = chord_mag * precision;
                    if confidence > max_confidence {
                        max_confidence = confidence;
                        best_chord = Some((r, q, reg));
                    }
                }
            }
        }
    }

    if let Some((r, q, reg)) = best_chord {
        let urgency = detect_urgency(samples, sample_rate);
        Some(Chord::new(r, q, urgency, reg))
    } else {
        None
    }
}

fn detect_urgency(samples: &[f32], sample_rate: u32) -> Urgency {
    let window_size = (0.01 * sample_rate as f64) as usize; // 10ms resolution
    let mut energy_envelope = Vec::new();

    for chunk in samples.chunks(window_size) {
        let rms: f32 = (chunk.iter().map(|&s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
        energy_envelope.push(rms);
    }

    let threshold = 0.05;
    let mut pulse_starts = Vec::new();
    let mut in_pulse = false;
    for (i, &e) in energy_envelope.iter().enumerate() {
        if e > threshold && !in_pulse {
            pulse_starts.push(i as f64 * window_size as f64 / sample_rate as f64);
            in_pulse = true;
        } else if e < threshold * 0.3 {
            in_pulse = false;
        }
    }

    match pulse_starts.len() {
        0 | 1 => Urgency::SlowPulse,
        2 => {
            let gap = pulse_starts[1] - pulse_starts[0];
            if gap > 0.35 {
                Urgency::Syncopated // 0.4s
            } else {
                Urgency::Medium // 0.3s
            }
        }
        3 => Urgency::FastPulse, // 0.18s, 0.36s
        _ => Urgency::FastPulse,
    }
}

pub fn decode_wav(path: &str) {
    match Sentence::from_wav(path) {
        Ok(s) => {
            println!("Decoded from WAV: {}", path);
            println!("Notation:  {}", s.notation());
            println!("Encoded:   {}", s.encode_base64());
            println!("\nMeaning:\n{}", s.meaning());
        }
        Err(e) => eprintln!("Failed to analyze/decode WAV: {path} ({})", e),
    }
}
