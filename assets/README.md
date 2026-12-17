# Kelp art

All pictures here were **generated with Google Gemini** (still pictures on 15 December 2026, Pebble's moves as short videos after that), then cut, reduced and recoloured by the scripts in `tooling/`. Keep this note in the public repository.

| Folder | What |
|---|---|
| `pebble/` | Pebble's moves, cut from video by `tooling/video_sprites.py`. `atlas.json` holds sizes, speeds and offsets. |
| `props/` | Sea life: `bigfish`, `fish`, `jelly`, `turtle`, `seal` |
| `scenes/` | `cove` (cross-section at the waterline), `cove_clear`, `night_cove`, `sea_floor`, `forest`, covers |
| `app/` | What goes inside the program, about 180 KB, packed by `tooling/sprites_rs.py`. Do not edit by hand. |
| `brand/` | App icon, `kelp.ico` from 16 to 256 |
| `mascot/` | The first Pebble, four frames a move. No longer used in the app. |
| `*/source`, `*_source.png` | Untouched downloads |

Every art pixel should cover the same whole number of screen pixels, with nearest-neighbour sampling.

## Known limits

- Gemini's visible sparkle was painted out of `cove_clear`, `night_cove` and `sea_floor` by `tooling/repaint.py`. It is still in `cove` and in the downloads. Generated pictures may also carry an invisible SynthID mark, which is left alone.
- The 16 px icon is a straight reduction and loses the face. It needs its own simple drawing.
- Before release, check Gemini's current terms for using and licensing generated art. An MIT licence on the code does not settle that.
