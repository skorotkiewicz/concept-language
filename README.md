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

<details>
  <summary>Digital over Analog (HAM Radio)</summary>

The audio protocol is designed to be transmitted over standard analog radio links (HF/VHF/UHF) without specialized hardware.

### Transmission
1. Connect your computer's **Audio Out** to your radio's **Mic/Data Input**.
2. Set your radio to **USB (Upper Sideband)** or **DATA** mode for the cleanest signal.
3. Play the generated `.wav` file or use the Web UI.

### Reception
1. Connect your radio's **Audio Out** to your computer's **Line In / Mic**.
2. Record the incoming signal as a `.wav` file (Mono is sufficient).
3. Run the decoder: `just cli -i incoming.wav`.
</details>

---

## Notation Reference

| Type | Symbols | Aliases |
| :--- | :--- | :--- |
| **Domain** (What?) | `C` <br> `D` <br> `E` <br> `F` <br> `G` <br> `A` <br> `B` <br> `C#` <br> `Eb` <br> `F#` <br> `Ab` <br> `Bb` | `self` <br> `you` <br> `time` <br> `space` <br> `want` <br> `action` <br> `question` <br> `we` <br> `danger` <br> `joy` <br> `loss` <br> `agree` |
| **Quality** (Feeling?) | `△` <br> `−` <br> `△7` <br> `ø` | `maj`/`pos` <br> `min`/`neg`/`-` <br> `open`/`hope`/`maj7` <br> `uncer`/`hd` |
| **Urgency** (Timing?) | `●○○` <br> `●●○` <br> `●●●` <br> `●○●` | `past` <br> `pres`/`calm` <br> `urgent`/`fast` <br> `fut`/`imagined` |
| **Register** (Who?) | `◯` <br> `◉` <br> `●` <br> `▪` | `self`/`i` <br> `you`/`directed` <br> `we`/`shared` <br> `world`/`collective` |


---
*768 Chords · 10 Bits each · URL-safe Base64 serialization*
