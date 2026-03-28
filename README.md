# Concept Language

A parallel semantic communication protocol. Each chord encodes a complete, multi-dimensional thought into a 10-bit value.

---

## How to use

Compose a thought by picking **one symbol** from each dimension:

1. **What?** `G` (Need / want)
2. **Feeling?** `△` (Maj, Positive)
3. **Timing?** `●●○` (Present / calm)
4. **Who?** `◯` (Self)

**Result:** `G△ ●●○ ◯` (I need/want something now, positively).

---

## Getting Started

Building and running requires [Rust](https://rust-lang.org) and [Just](https://github.com/casey/just).

```bash
just cli --repl         # Interactive CLI composer
just cli "[input]"     # Decode notation or Base64
just serve              # Launch interactive web demo
```

---

## WAV Audio

The protocol supports high-fidelity audio synthesis and analysis:

```bash
# Generate audio from notation or Base64
just cli "G maj Pres Self" -o output.wav

# Decode notation and meaning back from an audio file
just cli -i output.wav
```

---

## Digital over Analog (HAM Radio)

The audio protocol is designed to be transmitted over standard analog radio links (HF/VHF/UHF) without specialized hardware.

### Transmission
1. Connect your computer's **Audio Out** to your radio's **Mic/Data Input**.
2. Set your radio to **USB (Upper Sideband)** or **DATA** mode for the cleanest signal.
3. Play the generated `.wav` file or use the Web UI.

### Reception
1. Connect your radio's **Audio Out** to your computer's **Line In / Mic**.
2. Record the incoming signal as a `.wav` file (Mono is sufficient).
3. Run the decoder: `just cli -i incoming.wav`.

---

## Notation Reference

| Type | Symbols | Aliases |
| :--- | :--- | :--- |
| **Domain** (What?) | `C`, `D`, `E`, `F`, `G`, `A`, `B`, `C#`, `Eb`, `F#`, `Ab`, `Bb` | `self`, `you`, `time`, `space`, `want`, `action`, `question`, `we`, `danger`, `joy`, `loss`, `agree` |
| **Quality** (Feeling?) | `△`, `−`, `△7`, `ø` | `maj`/`pos`, `min`/`neg`/`-`, `open`/`hope`/`maj7`, `uncer`/`hd` |
| **Urgency** (Timing?) | `●○○`, `●●○`, `●●●`, `●○●` | `past`, `pres`/`calm`, `urgent`/`fast`, `fut`/`imagined` |
| **Register** (Who?) | `◯`, `◉`, `●`, `▪` | `self`/`i`, `you`/`directed`, `we`/`shared`, `world`/`collective` |

---
*768 Chords · 10 Bits each · URL-safe Base64 serialization*
