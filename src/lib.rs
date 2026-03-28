#[cfg(target_arch = "wasm32")]
pub mod wasm;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use std::fmt;

// ── Dimension 1: Root note = concept domain ──────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Root {
    C = 0,      // Self / identity
    D = 1,      // Other / you
    E = 2,      // Time / memory
    F = 3,      // Space / place
    G = 4,      // Need / want
    A = 5,      // Action / will
    B = 6,      // Question / unknown
    CSharp = 7, // Collective / we
    Eb = 8,     // Danger / warning
    FSharp = 9, // Joy / celebration
    Ab = 10,    // Loss / grief
    Bb = 11,    // Agreement / truth
}

impl Root {
    pub const ALL: [Root; 12] = [
        Root::C,
        Root::D,
        Root::E,
        Root::F,
        Root::G,
        Root::A,
        Root::B,
        Root::CSharp,
        Root::Eb,
        Root::FSharp,
        Root::Ab,
        Root::Bb,
    ];

    pub fn from_index(i: u8) -> Option<Root> {
        if i < 12 {
            Some(Self::ALL[i as usize])
        } else {
            None
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    /// Note name
    pub fn note(self) -> &'static str {
        match self {
            Root::C => "C",
            Root::D => "D",
            Root::E => "E",
            Root::F => "F",
            Root::G => "G",
            Root::A => "A",
            Root::B => "B",
            Root::CSharp => "C#",
            Root::Eb => "Eb",
            Root::FSharp => "F#",
            Root::Ab => "Ab",
            Root::Bb => "Bb",
        }
    }

    /// Semantic concept domain
    pub fn domain(self) -> &'static str {
        match self {
            Root::C => "Self / identity",
            Root::D => "Other / you",
            Root::E => "Time / memory",
            Root::F => "Space / place",
            Root::G => "Need / want",
            Root::A => "Action / will",
            Root::B => "Question / unknown",
            Root::CSharp => "Collective / we",
            Root::Eb => "Danger / warning",
            Root::FSharp => "Joy / celebration",
            Root::Ab => "Loss / grief",
            Root::Bb => "Agreement / truth",
        }
    }

    /// Base frequency in Hz (A4 = 440)
    pub fn freq(self) -> f64 {
        match self {
            Root::C => 261.6,
            Root::D => 293.7,
            Root::E => 329.6,
            Root::F => 349.2,
            Root::G => 392.0,
            Root::A => 440.0,
            Root::B => 493.9,
            Root::CSharp => 277.2,
            Root::Eb => 311.1,
            Root::FSharp => 370.0,
            Root::Ab => 415.3,
            Root::Bb => 466.2,
        }
    }

    /// Parse from note name string
    pub fn from_note(s: &str) -> Option<Root> {
        match s.trim() {
            "C" => Some(Root::C),
            "D" => Some(Root::D),
            "E" => Some(Root::E),
            "F" => Some(Root::F),
            "G" => Some(Root::G),
            "A" => Some(Root::A),
            "B" => Some(Root::B),
            "C#" => Some(Root::CSharp),
            "Eb" => Some(Root::Eb),
            "F#" => Some(Root::FSharp),
            "Ab" => Some(Root::Ab),
            "Bb" => Some(Root::Bb),
            _ => None,
        }
    }
}

impl fmt::Display for Root {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.note())
    }
}

// ── Dimension 2: Chord quality = emotional valence ───────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Quality {
    Major = 0,   // positive, affirming
    Minor = 1,   // negative, difficult
    Major7 = 2,  // hopeful, open
    HalfDim = 3, // uncertain, incomplete
}

impl Quality {
    pub const ALL: [Quality; 4] = [
        Quality::Major,
        Quality::Minor,
        Quality::Major7,
        Quality::HalfDim,
    ];

    pub fn from_index(i: u8) -> Option<Quality> {
        match i {
            0 => Some(Quality::Major),
            1 => Some(Quality::Minor),
            2 => Some(Quality::Major7),
            3 => Some(Quality::HalfDim),
            _ => None,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    /// Quality symbol
    pub fn symbol(self) -> &'static str {
        match self {
            Quality::Major => "△",
            Quality::Minor => "−",
            Quality::Major7 => "△7",
            Quality::HalfDim => "ø",
        }
    }

    /// Emotional valence description
    pub fn label(self) -> &'static str {
        match self {
            Quality::Major => "positive, affirming",
            Quality::Minor => "negative, difficult",
            Quality::Major7 => "hopeful, open",
            Quality::HalfDim => "uncertain, incomplete",
        }
    }

    /// Frequency ratios relative to root (for chord tones)
    pub fn ratios(self) -> &'static [f64] {
        match self {
            Quality::Major => &[1.0, 1.26, 1.5],
            Quality::Minor => &[1.0, 1.189, 1.5],
            Quality::Major7 => &[1.0, 1.26, 1.5, 1.888],
            Quality::HalfDim => &[1.0, 1.189, 1.414, 1.782],
        }
    }

    /// Parse from symbol string
    pub fn from_symbol(s: &str) -> Option<Quality> {
        match s.trim() {
            "△" => Some(Quality::Major),
            "−" | "-" => Some(Quality::Minor),
            "△7" => Some(Quality::Major7),
            "ø" => Some(Quality::HalfDim),
            _ => None,
        }
    }
}

impl fmt::Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

// ── Dimension 3: Rhythm pattern = urgency / tense ───────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Urgency {
    SlowPulse = 0,  // past / memory
    Medium = 1,     // present, calm
    FastPulse = 2,  // present, urgent
    Syncopated = 3, // future / imagined
}

impl Urgency {
    pub const ALL: [Urgency; 4] = [
        Urgency::SlowPulse,
        Urgency::Medium,
        Urgency::FastPulse,
        Urgency::Syncopated,
    ];

    pub fn from_index(i: u8) -> Option<Urgency> {
        match i {
            0 => Some(Urgency::SlowPulse),
            1 => Some(Urgency::Medium),
            2 => Some(Urgency::FastPulse),
            3 => Some(Urgency::Syncopated),
            _ => None,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    /// Rhythm symbol
    pub fn symbol(self) -> &'static str {
        match self {
            Urgency::SlowPulse => "●○○",
            Urgency::Medium => "●●○",
            Urgency::FastPulse => "●●●",
            Urgency::Syncopated => "●○●",
        }
    }

    /// Tense/urgency description
    pub fn label(self) -> &'static str {
        match self {
            Urgency::SlowPulse => "past / memory",
            Urgency::Medium => "present, calm",
            Urgency::FastPulse => "present, urgent",
            Urgency::Syncopated => "future / imagined",
        }
    }

    /// Beat offsets in seconds (for audio scheduling)
    pub fn beats(self) -> &'static [f64] {
        match self {
            Urgency::SlowPulse => &[0.0],
            Urgency::Medium => &[0.0, 0.3],
            Urgency::FastPulse => &[0.0, 0.18, 0.36],
            Urgency::Syncopated => &[0.0, 0.4],
        }
    }

    /// Parse from symbol string
    pub fn from_symbol(s: &str) -> Option<Urgency> {
        match s.trim() {
            "●○○" => Some(Urgency::SlowPulse),
            "●●○" => Some(Urgency::Medium),
            "●●●" => Some(Urgency::FastPulse),
            "●○●" => Some(Urgency::Syncopated),
            _ => None,
        }
    }
}

impl fmt::Display for Urgency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

// ── Dimension 4: Register = perspective / subject ───────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Register {
    High = 0,    // self (I)
    MidHigh = 1, // you (directed)
    MidLow = 2,  // we / shared
    Low = 3,     // collective / world
}

impl Register {
    pub const ALL: [Register; 4] = [
        Register::High,
        Register::MidHigh,
        Register::MidLow,
        Register::Low,
    ];

    pub fn from_index(i: u8) -> Option<Register> {
        match i {
            0 => Some(Register::High),
            1 => Some(Register::MidHigh),
            2 => Some(Register::MidLow),
            3 => Some(Register::Low),
            _ => None,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    /// Register symbol
    pub fn symbol(self) -> &'static str {
        match self {
            Register::High => "◯",
            Register::MidHigh => "◉",
            Register::MidLow => "●",
            Register::Low => "▪",
        }
    }

    /// Perspective description
    pub fn label(self) -> &'static str {
        match self {
            Register::High => "self (I)",
            Register::MidHigh => "you (directed)",
            Register::MidLow => "we / shared",
            Register::Low => "collective / world",
        }
    }

    /// Octave multiplier for frequency
    pub fn multiplier(self) -> f64 {
        match self {
            Register::High => 2.0,
            Register::MidHigh => 1.5,
            Register::MidLow => 1.0,
            Register::Low => 0.75,
        }
    }

    /// Parse from symbol string
    pub fn from_symbol(s: &str) -> Option<Register> {
        match s.trim() {
            "◯" => Some(Register::High),
            "◉" => Some(Register::MidHigh),
            "●" => Some(Register::MidLow),
            "▪" => Some(Register::Low),
            _ => None,
        }
    }
}

impl fmt::Display for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

// ── Chord: one complete thought ─────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Chord {
    pub root: Root,
    pub quality: Quality,
    pub urgency: Urgency,
    pub register: Register,
}

impl Chord {
    pub fn new(root: Root, quality: Quality, urgency: Urgency, register: Register) -> Self {
        Self {
            root,
            quality,
            urgency,
            register,
        }
    }

    /// Create from dimension indices (root 0-11, others 0-3)
    pub fn from_indices(root: u8, quality: u8, urgency: u8, register: u8) -> Option<Self> {
        Some(Self {
            root: Root::from_index(root)?,
            quality: Quality::from_index(quality)?,
            urgency: Urgency::from_index(urgency)?,
            register: Register::from_index(register)?,
        })
    }

    // ── Encoding ────────────────────────────────────────────────────

    /// Encode chord as a compact u16.
    ///
    /// Layout: root(4 bits) | quality(2 bits) | urgency(2 bits) | register(2 bits)
    /// Total: 10 bits used, fits in u16.
    /// 12 × 4 × 4 × 4 = 768 possible chords.
    pub fn encode(&self) -> u16 {
        let r = self.root.index() as u16;
        let q = self.quality.index() as u16;
        let u = self.urgency.index() as u16;
        let reg = self.register.index() as u16;
        (r << 6) | (q << 4) | (u << 2) | reg
    }

    /// Decode chord from compact u16.
    pub fn decode(encoded: u16) -> Option<Self> {
        let r = ((encoded >> 6) & 0x0F) as u8;
        let q = ((encoded >> 4) & 0x03) as u8;
        let u = ((encoded >> 2) & 0x03) as u8;
        let reg = (encoded & 0x03) as u8;
        Self::from_indices(r, q, u, reg)
    }

    // ── Notation ────────────────────────────────────────────────────

    /// Notation string: e.g. "C△ ●●● ◯"
    pub fn notation(&self) -> String {
        format!(
            "{}{} {} {}",
            self.root.note(),
            self.quality.symbol(),
            self.urgency.symbol(),
            self.register.symbol()
        )
    }

    /// Parse from notation string.
    ///
    /// Expected format: "{root}{quality} {urgency} {register}"
    /// e.g. "C△ ●●● ◯" or "F#△7 ●○○ ▪"
    pub fn from_notation(s: &str) -> Option<Self> {
        let s = s.trim();

        // Split into parts by whitespace
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 3 {
            return None;
        }

        // Part 1: root + quality (e.g. "C△", "F#△7", "Ebø")
        let root_quality = parts[0];

        // Try to split root from quality — root is 1-2 chars (note name), rest is quality
        let (root, quality) = parse_root_quality(root_quality)?;

        // Part 2: urgency symbol
        let urgency = Urgency::from_symbol(parts[1])?;

        // Part 3: register symbol
        let register = Register::from_symbol(parts[2])?;

        Some(Self {
            root,
            quality,
            urgency,
            register,
        })
    }

    // ── Semantic description ────────────────────────────────────────

    /// Human-readable meaning of this chord
    pub fn meaning(&self) -> String {
        format!(
            "{} — felt as {} — {} — from perspective of {}",
            self.root.domain(),
            self.quality.label(),
            self.urgency.label(),
            self.register.label()
        )
    }

    // ── Audio ───────────────────────────────────────────────────────

    /// Frequencies for this chord's tones (Hz).
    /// Combines root frequency × register multiplier × quality ratios.
    pub fn frequencies(&self) -> Vec<f64> {
        let base = self.root.freq() * self.register.multiplier();
        self.quality.ratios().iter().map(|&r| base * r).collect()
    }

    /// Beat timing offsets in seconds for this chord's rhythm pattern.
    pub fn beat_offsets(&self) -> &[f64] {
        self.urgency.beats()
    }

    /// Information content in bits (~9.58 bits per chord)
    pub fn bits() -> f64 {
        (12.0_f64).log2() + (4.0_f64).log2() + (4.0_f64).log2() + (4.0_f64).log2()
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.notation())
    }
}

/// Parse a combined root+quality string like "C△", "F#△7", "Eb−"
fn parse_root_quality(s: &str) -> Option<(Root, Quality)> {
    // Try 2-char root first (sharps/flats: C#, Eb, F#, Ab, Bb)
    if s.len() >= 2 {
        let two_char_roots = ["C#", "Eb", "F#", "Ab", "Bb"];
        for &root_str in &two_char_roots {
            if let Some(quality_str) = s.strip_prefix(root_str) {
                let root = Root::from_note(root_str)?;
                let quality = Quality::from_symbol(quality_str)?;
                return Some((root, quality));
            }
        }
    }

    // Single-char root
    if !s.is_empty() {
        let first = &s[..1];
        if let Some(root) = Root::from_note(first) {
            let quality_str = &s[1..];
            let quality = Quality::from_symbol(quality_str)?;
            return Some((root, quality));
        }
    }

    None
}

// ── Sentence: sequence of chords ────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sentence {
    pub chords: Vec<Chord>,
}

impl Sentence {
    pub fn new(chords: Vec<Chord>) -> Self {
        Self { chords }
    }

    pub fn push(&mut self, chord: Chord) {
        self.chords.push(chord);
    }

    pub fn len(&self) -> usize {
        self.chords.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chords.is_empty()
    }

    /// Encode sentence to Base64 URL-safe string.
    /// Each chord → 2 bytes (u16 big-endian), all packed, then Base64'd.
    pub fn encode_base64(&self) -> String {
        let bytes: Vec<u8> = self
            .chords
            .iter()
            .flat_map(|c| c.encode().to_be_bytes())
            .collect();
        URL_SAFE_NO_PAD.encode(&bytes)
    }

    /// Decode sentence from Base64 URL-safe string.
    pub fn decode_base64(encoded: &str) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(encoded).ok()?;
        if bytes.len() % 2 != 0 {
            return None;
        }
        let chords: Option<Vec<Chord>> = bytes
            .chunks_exact(2)
            .map(|chunk| {
                let val = u16::from_be_bytes([chunk[0], chunk[1]]);
                Chord::decode(val)
            })
            .collect();
        Some(Sentence::new(chords?))
    }

    /// Full notation of sentence, chords separated by " | "
    pub fn notation(&self) -> String {
        self.chords
            .iter()
            .map(|c| c.notation())
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// Parse sentence from notation.
    /// Chords separated by "|" or newlines.
    pub fn from_notation(s: &str) -> Option<Self> {
        let chords: Option<Vec<Chord>> = s
            .split(['|', '\n'])
            .map(|part| part.trim())
            .filter(|part| !part.is_empty())
            .map(Chord::from_notation)
            .collect();
        Some(Sentence::new(chords?))
    }

    /// Human-readable meaning of entire sentence
    pub fn meaning(&self) -> String {
        self.chords
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{}. {}", i + 1, c.meaning()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Total information content in bits
    pub fn total_bits(&self) -> f64 {
        self.chords.len() as f64 * Chord::bits()
    }

    /// Serialize to JSON
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Deserialize from JSON
    pub fn from_json(json: &str) -> Option<Self> {
        serde_json::from_str(json).ok()
    }
}

impl fmt::Display for Sentence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.notation())
    }
}

// ── Tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chord_encode_decode_roundtrip() {
        // Test all 768 possible chords
        for r in Root::ALL {
            for q in Quality::ALL {
                for u in Urgency::ALL {
                    for reg in Register::ALL {
                        let chord = Chord::new(r, q, u, reg);
                        let encoded = chord.encode();
                        let decoded = Chord::decode(encoded).unwrap();
                        assert_eq!(chord, decoded, "Failed roundtrip for {}", chord.notation());
                    }
                }
            }
        }
    }

    #[test]
    fn test_chord_notation_roundtrip() {
        let cases = [
            (Root::C, Quality::Major, Urgency::FastPulse, Register::High),
            (
                Root::FSharp,
                Quality::Major7,
                Urgency::SlowPulse,
                Register::Low,
            ),
            (Root::Eb, Quality::Minor, Urgency::Medium, Register::MidLow),
            (
                Root::Bb,
                Quality::HalfDim,
                Urgency::Syncopated,
                Register::MidHigh,
            ),
        ];
        for (r, q, u, reg) in cases {
            let chord = Chord::new(r, q, u, reg);
            let notation = chord.notation();
            let parsed = Chord::from_notation(&notation).unwrap();
            assert_eq!(chord, parsed, "Failed notation roundtrip for {notation}");
        }
    }

    #[test]
    fn test_sentence_base64_roundtrip() {
        let sentence = Sentence::new(vec![
            Chord::new(Root::C, Quality::Major, Urgency::FastPulse, Register::High),
            Chord::new(
                Root::B,
                Quality::HalfDim,
                Urgency::Syncopated,
                Register::MidHigh,
            ),
            Chord::new(Root::D, Quality::Minor, Urgency::Medium, Register::MidLow),
        ]);
        let encoded = sentence.encode_base64();
        let decoded = Sentence::decode_base64(&encoded).unwrap();
        assert_eq!(sentence, decoded);
    }

    #[test]
    fn test_sentence_notation_roundtrip() {
        let sentence = Sentence::new(vec![
            Chord::new(Root::C, Quality::Major, Urgency::FastPulse, Register::High),
            Chord::new(
                Root::FSharp,
                Quality::Major7,
                Urgency::SlowPulse,
                Register::Low,
            ),
        ]);
        let notation = sentence.notation();
        let parsed = Sentence::from_notation(&notation).unwrap();
        assert_eq!(sentence, parsed);
    }

    #[test]
    fn test_chord_from_indices() {
        let chord = Chord::from_indices(0, 0, 2, 0).unwrap();
        assert_eq!(chord.root, Root::C);
        assert_eq!(chord.quality, Quality::Major);
        assert_eq!(chord.urgency, Urgency::FastPulse);
        assert_eq!(chord.register, Register::High);
    }

    #[test]
    fn test_chord_from_indices_invalid() {
        assert!(Chord::from_indices(12, 0, 0, 0).is_none());
        assert!(Chord::from_indices(0, 4, 0, 0).is_none());
        assert!(Chord::from_indices(0, 0, 4, 0).is_none());
        assert!(Chord::from_indices(0, 0, 0, 4).is_none());
    }

    #[test]
    fn test_frequencies() {
        let chord = Chord::new(Root::A, Quality::Major, Urgency::Medium, Register::MidLow);
        let freqs = chord.frequencies();
        assert_eq!(freqs.len(), 3);
        assert!((freqs[0] - 440.0).abs() < 0.01); // A4 × 1.0 mult × 1.0 ratio
        assert!((freqs[1] - 554.4).abs() < 0.1); // 440 × 1.26
        assert!((freqs[2] - 660.0).abs() < 0.1); // 440 × 1.5
    }

    #[test]
    fn test_meaning() {
        let chord = Chord::new(Root::C, Quality::Major, Urgency::FastPulse, Register::High);
        let meaning = chord.meaning();
        assert!(meaning.contains("Self / identity"));
        assert!(meaning.contains("positive, affirming"));
        assert!(meaning.contains("present, urgent"));
        assert!(meaning.contains("self (I)"));
    }

    #[test]
    fn test_bits() {
        let bits = Chord::bits();
        assert!((bits - 9.585).abs() < 0.01);
    }

    #[test]
    fn test_sentence_json_roundtrip() {
        let sentence = Sentence::new(vec![
            Chord::new(Root::C, Quality::Major, Urgency::FastPulse, Register::High),
            Chord::new(Root::D, Quality::Minor, Urgency::Medium, Register::MidLow),
        ]);
        let json = sentence.to_json();
        let parsed = Sentence::from_json(&json).unwrap();
        assert_eq!(sentence, parsed);
    }

    #[test]
    fn test_encode_known_value() {
        // C△ = root 0, quality 0, urgency 0, register 0 → 0b0000_00_00_00 = 0
        let chord = Chord::new(Root::C, Quality::Major, Urgency::SlowPulse, Register::High);
        assert_eq!(chord.encode(), 0);

        // Bb ø = root 11, quality 3, urgency 3, register 3
        // = 0b1011_11_11_11 = 767
        let chord = Chord::new(
            Root::Bb,
            Quality::HalfDim,
            Urgency::Syncopated,
            Register::Low,
        );
        assert_eq!(chord.encode(), 767);
    }
}
