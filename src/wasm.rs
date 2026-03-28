use wasm_bindgen::prelude::*;

use crate::{Chord, Sentence};

// ── Single Chord Operations ─────────────────────────────────────────

/// Encode a chord from dimension indices to compact u16.
/// root: 0-11, quality: 0-3, urgency: 0-3, register: 0-3
#[wasm_bindgen]
pub fn encode_chord(root: u8, quality: u8, urgency: u8, register: u8) -> Result<u16, JsError> {
    Chord::from_indices(root, quality, urgency, register)
        .map(|c| c.encode())
        .ok_or_else(|| JsError::new("Invalid dimension indices"))
}

/// Decode a u16 to chord, returned as JSON string:
/// {"root":0,"quality":0,"urgency":0,"register":0,"notation":"C△ ●○○ ◯","meaning":"..."}
#[wasm_bindgen]
pub fn decode_chord(encoded: u16) -> Result<String, JsError> {
    let chord = Chord::decode(encoded).ok_or_else(|| JsError::new("Invalid encoded value"))?;

    let result = serde_json::json!({
        "root": chord.root.index(),
        "quality": chord.quality.index(),
        "urgency": chord.urgency.index(),
        "register": chord.register.index(),
        "notation": chord.notation(),
        "meaning": chord.meaning(),
        "root_note": chord.root.note(),
        "root_domain": chord.root.domain(),
        "quality_symbol": chord.quality.symbol(),
        "quality_label": chord.quality.label(),
        "urgency_symbol": chord.urgency.symbol(),
        "urgency_label": chord.urgency.label(),
        "register_symbol": chord.register.symbol(),
        "register_label": chord.register.label(),
    });

    Ok(result.to_string())
}

/// Get the notation string for a chord (e.g. "C△ ●●● ◯")
#[wasm_bindgen]
pub fn chord_to_notation(
    root: u8,
    quality: u8,
    urgency: u8,
    register: u8,
) -> Result<String, JsError> {
    Chord::from_indices(root, quality, urgency, register)
        .map(|c| c.notation())
        .ok_or_else(|| JsError::new("Invalid dimension indices"))
}

/// Parse a notation string to chord indices, returns JSON
#[wasm_bindgen]
pub fn notation_to_chord(notation: &str) -> Result<String, JsError> {
    let chord =
        Chord::from_notation(notation).ok_or_else(|| JsError::new("Invalid notation string"))?;

    let result = serde_json::json!({
        "root": chord.root.index(),
        "quality": chord.quality.index(),
        "urgency": chord.urgency.index(),
        "register": chord.register.index(),
    });

    Ok(result.to_string())
}

/// Get meaning description for a chord
#[wasm_bindgen]
pub fn chord_meaning(root: u8, quality: u8, urgency: u8, register: u8) -> Result<String, JsError> {
    Chord::from_indices(root, quality, urgency, register)
        .map(|c| c.meaning())
        .ok_or_else(|| JsError::new("Invalid dimension indices"))
}

/// Get frequencies for a chord as JSON array of f64
#[wasm_bindgen]
pub fn chord_frequencies(root: u8, quality: u8, register: u8) -> Result<String, JsError> {
    let chord = Chord::from_indices(root, quality, 0, register)
        .ok_or_else(|| JsError::new("Invalid indices"))?;
    let freqs = chord.frequencies();
    Ok(serde_json::to_string(&freqs).unwrap_or_default())
}

/// Get beat offsets for an urgency pattern as JSON array of f64
#[wasm_bindgen]
pub fn urgency_beats(urgency: u8) -> Result<String, JsError> {
    let urg =
        crate::Urgency::from_index(urgency).ok_or_else(|| JsError::new("Invalid urgency index"))?;
    Ok(serde_json::to_string(urg.beats()).unwrap_or_default())
}

// ── Sentence Operations ─────────────────────────────────────────────

/// Encode a sentence (JSON array of chord objects) to Base64 string
/// Input: JSON like [{"root":0,"quality":0,"urgency":2,"register":0}, ...]
#[wasm_bindgen]
pub fn encode_sentence(chords_json: &str) -> Result<String, JsError> {
    let raw: Vec<serde_json::Value> =
        serde_json::from_str(chords_json).map_err(|e| JsError::new(&e.to_string()))?;

    let chords: Result<Vec<Chord>, JsError> = raw
        .iter()
        .map(|v| {
            let r = v["root"].as_u64().unwrap_or(0) as u8;
            let q = v["quality"].as_u64().unwrap_or(0) as u8;
            let u = v["urgency"].as_u64().unwrap_or(0) as u8;
            let reg = v["register"].as_u64().unwrap_or(0) as u8;
            Chord::from_indices(r, q, u, reg)
                .ok_or_else(|| JsError::new("Invalid chord in sentence"))
        })
        .collect();

    Ok(Sentence::new(chords?).encode_base64())
}

/// Decode a Base64-encoded sentence to JSON array of chord objects
#[wasm_bindgen]
pub fn decode_sentence(encoded: &str) -> Result<String, JsError> {
    let sentence =
        Sentence::decode_base64(encoded).ok_or_else(|| JsError::new("Invalid encoded sentence"))?;

    let result: Vec<serde_json::Value> = sentence
        .chords
        .iter()
        .map(|c| {
            serde_json::json!({
                "root": c.root.index(),
                "quality": c.quality.index(),
                "urgency": c.urgency.index(),
                "register": c.register.index(),
                "notation": c.notation(),
                "meaning": c.meaning(),
            })
        })
        .collect();

    Ok(serde_json::to_string(&result).unwrap_or_default())
}

/// Get the notation for a full sentence from Base64
#[wasm_bindgen]
pub fn sentence_notation(encoded: &str) -> Result<String, JsError> {
    let sentence =
        Sentence::decode_base64(encoded).ok_or_else(|| JsError::new("Invalid encoded sentence"))?;
    Ok(sentence.notation())
}

/// Get semantic meaning of a full sentence from Base64
#[wasm_bindgen]
pub fn sentence_meaning(encoded: &str) -> Result<String, JsError> {
    let sentence =
        Sentence::decode_base64(encoded).ok_or_else(|| JsError::new("Invalid encoded sentence"))?;
    Ok(sentence.meaning())
}

/// Get information content in bits per chord
#[wasm_bindgen]
pub fn bits_per_chord() -> f64 {
    Chord::bits()
}

/// Get total dimension counts as JSON
/// Returns: {"roots":12,"qualities":4,"urgencies":4,"registers":4,"total_chords":768}
#[wasm_bindgen]
pub fn language_info() -> String {
    serde_json::json!({
        "roots": 12,
        "qualities": 4,
        "urgencies": 4,
        "registers": 4,
        "total_chords": 768,
        "bits_per_chord": Chord::bits(),
    })
    .to_string()
}
