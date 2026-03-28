# Concept Language

A parallel semantic communication protocol. Each chord encodes a complete, multi-dimensional thought into a 10-bit value.

---

## How to use

Compose a thought by picking **one symbol** from each dimension:

1. **What?** `G` (Need / want)
2. **Feeling?** `△` (Maj)
3. **Timing?** `●●○` (Pres)
4. **Who?** `◯` (Self)

**Result:** `G△ ●●○ ◯` (I need/want something now, positively).

---

## Getting Started

Building and running requires [Rust](https://rust-lang.org) and [Just](https://github.com/casey/just).

```bash
just cli --repl         # Interactive CLI composer
just cli -- "[Base64]"  # Decode a concept sentence
just serve              # Launch interactive web demo
```

---

## Notation Reference (Copy these symbols)

| Type | Symbols |
| :--- | :--- |
| **Domain** (What?) | `C` (Self / identity), `D` (Other / you), `E` (Time / memory), `F` (Space / place), `G` (Need / want), `A` (Action / will), `B` (Question / unknown), `C#` (Collective / we), `Eb` (Danger / warning), `F#` (Joy / celebration), `Ab` (Loss / grief), `Bb` (Agreement / truth) |
| **Quality** (Feeling?) | `△` (positive, affirming), `−` (negative, difficult), `△7` (hopeful, open), `ø` (uncertain, incomplete) |
| **Urgency** (Timing?) | `●○○` (Past), `●●○` (Pres), `●●●` (Urgent), `●○●` (Fut) |
| **Register** (Who?) | `◯` (Self), `◉` (You), `●` (We), `▪` (World) |

---
*768 Chords · 10 Bits each · URL-safe Base64 serialization*
