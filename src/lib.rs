use base64::{Engine as _, engine::general_purpose};
use serde::{Deserialize, Serialize};
pub mod dimensions;
pub use crate::dimensions::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

    pub fn frequencies(&self) -> Vec<f64> {
        let base_f = self.root.freq() * self.register.multiplier();
        self.quality.ratios().iter().map(|&r| base_f * r).collect()
    }

    pub fn notation(&self) -> String {
        format!(
            "{}{} {} {}",
            self.root.symbol(),
            self.quality.symbol(),
            self.urgency.symbol(),
            self.register.symbol()
        )
    }

    pub fn meaning(&self) -> String {
        format!(
            "{}: {} — {} — {} — from perspective of {}",
            self.root.symbol(),
            self.root.meaning(),
            self.quality.meaning(),
            self.urgency.meaning(),
            self.register.meaning()
        )
    }

    pub fn encode_u16(&self) -> u16 {
        let r = Root::ALL.iter().position(|&x| x == self.root).unwrap() as u16;
        let q = Quality::ALL
            .iter()
            .position(|&x| x == self.quality)
            .unwrap() as u16;
        let u = Urgency::ALL
            .iter()
            .position(|&x| x == self.urgency)
            .unwrap() as u16;
        let reg = Register::ALL
            .iter()
            .position(|&x| x == self.register)
            .unwrap() as u16;

        (r << 6) | (q << 4) | (u << 2) | reg
    }

    pub fn decode_u16(val: u16) -> Option<Self> {
        let r_idx = ((val >> 6) & 0x0F) as usize;
        let q_idx = ((val >> 4) & 0x03) as usize;
        let u_idx = ((val >> 2) & 0x03) as usize;
        let reg_idx = (val & 0x03) as usize;

        if r_idx < 12 && q_idx < 4 && u_idx < 4 && reg_idx < 4 {
            Some(Chord::new(
                Root::ALL[r_idx],
                Quality::ALL[q_idx],
                Urgency::ALL[u_idx],
                Register::ALL[reg_idx],
            ))
        } else {
            None
        }
    }

    pub fn bits() -> f64 {
        (12.0 * 4.0 * 4.0 * 4.0_f64).log2()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sentence {
    pub chords: Vec<Chord>,
}

impl Sentence {
    pub fn new(chords: Vec<Chord>) -> Self {
        Self { chords }
    }

    pub fn encode_base64(&self) -> String {
        let mut bytes = Vec::new();
        for chord in &self.chords {
            let val = chord.encode_u16();
            bytes.push((val >> 8) as u8);
            bytes.push((val & 0xFF) as u8);
        }
        general_purpose::URL_SAFE_NO_PAD.encode(&bytes)
    }

    pub fn decode_base64(s: &str) -> Option<Self> {
        let bytes = general_purpose::URL_SAFE_NO_PAD.decode(s).ok()?;
        if bytes.len() % 2 != 0 {
            return None;
        }
        let mut chords = Vec::new();
        for chunk in bytes.chunks(2) {
            if let [high, low] = chunk {
                let val = ((*high as u16) << 8) | (*low as u16);
                chords.push(Chord::decode_u16(val)?);
            }
        }
        Some(Sentence::new(chords))
    }

    pub fn notation(&self) -> String {
        self.chords
            .iter()
            .map(|c| c.notation())
            .collect::<Vec<_>>()
            .join(" | ")
    }

    pub fn meaning(&self) -> String {
        self.chords
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{}. {}", i + 1, c.meaning()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn len(&self) -> usize {
        self.chords.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chords.is_empty()
    }

    pub fn total_bits(&self) -> f64 {
        self.chords.len() as f64 * Chord::bits()
    }

    pub fn from_notation(input: &str) -> Option<Self> {
        let mut chords = Vec::new();
        let parts: Vec<&str> = input.split('|').collect();
        for p in parts {
            let p = p.trim();
            if p.is_empty() {
                continue;
            }
            chords.push(Self::parse_chord(p)?);
        }
        if chords.is_empty() {
            None
        } else {
            Some(Sentence::new(chords))
        }
    }

    fn parse_chord(input: &str) -> Option<Chord> {
        let tokens: Vec<&str> = input.split_whitespace().collect();
        if tokens.is_empty() {
            return None;
        }

        let (r_token, q_token, u_token, reg_token) = if tokens.len() >= 4 {
            (tokens[0], tokens[1], tokens[2], tokens[3])
        } else if tokens.len() == 3 {
            // Concatenated Root+Quality (e.g. "G△" or "C#maj")
            let first = tokens[0];
            // Try to find a root symbol at the start
            let mut found = None;
            // Sort by symbol length descending for greedy match (C# before C)
            let mut roots = Root::ALL.to_vec();
            roots.sort_by_key(|r| r.symbol().len());
            roots.reverse();

            for r in roots {
                let sym = r.symbol().to_lowercase();
                if first.to_lowercase().starts_with(&sym) {
                    found = Some((r, &first[sym.len()..]));
                    break;
                }
            }

            if let Some((root_val, q)) = found {
                // Root is Copy, and root_val.symbol() is &'static str.
                (root_val.symbol(), q, tokens[1], tokens[2])
            } else {
                return None;
            }
        } else {
            return None;
        };

        let root = Root::ALL
            .iter()
            .find(|r| {
                let t = r_token.to_lowercase();
                r.aliases().iter().any(|&a| a.to_lowercase() == t)
            })
            .copied()?;

        let qual = Quality::ALL
            .iter()
            .find(|q| {
                let t = q_token.to_lowercase();
                q.aliases().iter().any(|&a| a.to_lowercase() == t)
            })
            .copied()?;

        let urg = Urgency::ALL
            .iter()
            .find(|u| {
                let t = u_token.to_lowercase();
                u.aliases().iter().any(|&a| a.to_lowercase() == t)
            })
            .copied()?;

        let reg = Register::ALL
            .iter()
            .find(|r| {
                let t = reg_token.to_lowercase();
                r.aliases().iter().any(|&a| a.to_lowercase() == t)
            })
            .copied()?;

        Some(Chord::new(root, qual, urg, reg))
    }
}

pub mod wav;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity_consistency() {
        for &r in &Root::ALL {
            for &q in &Quality::ALL {
                for &u in &Urgency::ALL {
                    for &reg in &Register::ALL {
                        let c = Chord::new(r, q, u, reg);
                        let encoded = c.encode_u16();
                        let decoded = Chord::decode_u16(encoded).unwrap();
                        assert_eq!(c, decoded);
                    }
                }
            }
        }
    }

    #[test]
    fn test_sentence_roundtrip() {
        let input = "C maj Pres Self | D min Past World";
        let s = Sentence::from_notation(input).unwrap();
        let b64 = s.encode_base64();
        let s2 = Sentence::decode_base64(&b64).unwrap();
        assert_eq!(s, s2);
    }

    #[test]
    fn test_multi_chord_roundtrip() {
        let s = Sentence::from_notation("C# min Past Self | Ab min Past Self | G min Past Self")
            .unwrap();
        let path = "test_roundtrip.wav";
        s.to_wav(path).unwrap();

        let s2 = Sentence::from_wav(path).unwrap();
        std::fs::remove_file(path).ok();

        assert_eq!(s, s2);
    }

    #[test]
    fn test_regression_aa_gbc_qb() {
        // User reported failure: AAgBCQBIAhsBSg
        let b64 = "AAgBCQBIAhsBSg";
        let s = Sentence::decode_base64(b64).expect("Should decode b64");
        let path = "regression_1.wav";
        s.to_wav(path).unwrap();

        let s2 = Sentence::from_wav(path).unwrap();
        std::fs::remove_file(path).ok();

        assert_eq!(
            s.notation(),
            s2.notation(),
            "Notation mismatch for AAgBCQBIAhsBSg"
        );
    }

    #[test]
    fn test_regression_ad_ick_ges() {
        // User reported failure: AdICkgES
        let b64 = "AdICkgES";
        let s = Sentence::decode_base64(b64).expect("Should decode b64");
        let path = "regression_2.wav";
        s.to_wav(path).unwrap();

        let s2 = Sentence::from_wav(path).unwrap();
        std::fs::remove_file(path).ok();

        assert_eq!(
            s.notation(),
            s2.notation(),
            "Notation mismatch for AdICkgES"
        );
    }
}
