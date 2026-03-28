# 📐 Extending the Dimensions

The Concept Language is designed to be extensible. You can add new "Aliases" (words) without breaking the protocol, or add new "Variants" (concepts) by updating the registry.

---

## 1. Adding a New Alias
An alias is a new word that triggers an existing concept. For example, making "Now" map to the "Present" urgency.

### In Rust (`src/dimensions.rs`)
Find the `aliases()` method for the dimension and add your word:
```rust
Urgency::Medium => vec!["pres", "present", "now", "immediately", "●●○"],
```

### In Web (`web/index.html`)
Update the `aliases` array for the corresponding object:
```javascript
{ sym: '●●○', name: 'Medium', label: 'present, calm', beats: [0, 0.3], aliases: ['med', 'now', 'pres'] },
```

---

## 2. Adding a New Variant
A variant is a new concept (e.g., adding a 13th Root or a 5th Quality).

### Step A: Update Rust (`src/dimensions.rs`)
1.  Add the variant to the **Enum**.
2.  Add the variant to the **`ALL`** array.
3.  Update the **Metadata methods**: `symbol()`, `meaning()`, `aliases()`, and the acoustic logic (`freq()`, `ratios()`, `beats()`, or `multiplier()`).

### Step B: Update Web (`web/index.html`)
Add the new object to the corresponding constant array (`ROOTS`, `QUALITIES`, `URGENCIES`, or `REGISTERS`).

---

## ⚠️ Protocol Warning: The 10-Bit Limit

The protocol encodes each chord into exactly **10 bits** inside a `u16`:

| Dimension | Bit Depth | Capacity | Current |
| :--- | :--- | :--- | :--- |
| **Root** | 4 bits | 16 variants | 12 |
| **Quality** | 2 bits | 4 variants | 4 |
| **Urgency** | 2 bits | 4 variants | 4 |
| **Register** | 2 bits | 4 variants | 4 |

> [!CAUTION]
> **If you exceed the Capacity:**
> 1. You can add up to **4 more Roots** without changing the bit-mask.
> 2. If you add a **5th Quality, Urgency, or Register**, you must increase their bit-depth and update the bit-shifting logic in `Chord::encode_u16` (`lib.rs`) and `encodeChord` (`web/index.html`).
> 3. This will break compatibility with all existing Base64 strings.

---

## 3. Acoustic Design
When adding a new Variant, ensure the acoustic values are unique:
- **Roots**: Use the Equal Temperament formula ($440 \cdot 1.059463^{n}$).
- **Qualities**: Use frequency ratios (e.g., `1.5` for a perfect fifth).
- **Urgency**: Define pulse timings in seconds (e.g., `vec![0.0, 0.25, 0.5]`).
- **Register**: Set a frequency multiplier (e.g., `0.5` for one octave down).
