# Kelp art

All pictures here were **generated with Google Gemini (Nano Banana)** on 15 December 2026, then cut, reduced and recoloured by the scripts in `tooling/`. Keep this note in the public repository.

| Folder | What | Native size |
|---|---|---|
| `mascot/` | Thirteen Pebble animations, four frames each. `atlas.json` holds sizes and speeds. | about 50 px tall |
| `props/` | Sea life: `bigfish`, `fish`, `jelly`, `turtle`, `seal`, four frames each | 15 to 51 px tall |
| `scenes/` | `cove` (cross-section at the waterline), `cove_clear` (the same without fish), `night_cove`, `sea_floor`, `cover_low_tide` | 480 × 270 |
| `brand/` | App icon, `kelp.ico` from 16 to 256 | 64 × 64 grid |
| `*/source`, `*_source.png` | Untouched downloads | |

Scale by whole numbers with nearest-neighbour sampling.

## Known limits

- Gemini's visible sparkle is still in the bottom-right corner of `cove`, `cove_clear`, `night_cove` and `sea_floor`. It is visible on the art board, and can show on the website at some window sizes. Redraw that corner before using the scenes uncropped.
- Two sparkle-marked frames (sleep 4, celebrate 4) repeat an earlier frame. Walk 3 and 4 and working 3 and 4 are mirrored copies. Swim 3 and 4 were drawn facing left, so they are mirrored. Seal 4 and turtle 4 repeat earlier frames.
- The 16 px icon is a straight reduction and loses the face. It needs its own simple drawing.
- Before release, check Gemini's current terms for using and licensing generated art. An MIT licence on the code does not settle that.
