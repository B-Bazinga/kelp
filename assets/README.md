# Art

| Folder | What | Made by |
|---|---|---|
| `pebble/` | Pebble's moves, side by side on one strip each. `idle.png` has the most detail, `idle_m.png` half of it, `idle_s.png` is for very small places. `atlas.json` holds sizes, speeds and offsets | |
| `props/` | Sea life: fish, jellyfish, turtle and seal | |
| `scenes/` | The paintings: the cove by day and by night, the sea floor, the kelp forest, and the covers of the made-up songs | |
| `stage/` | The four scenes behind the music | `tooling/stage_art.py` |
| `record/` | The vinyl and the light on it | `tooling/record_art.py` |
| `app/` | What goes inside the program, about 1.2 MB. Do not edit by hand | `tooling/sprites_rs.py` |
| `brand/` | The icon, from 16 to 256 pixels in `kelp.ico` | |
| `fonts/` | The four fonts, cut down to what Kelp uses, with their licences | `tooling/pack_assets.py` |
| `licences/` | Licence texts that go into `THIRD-PARTY.txt` | |

Every art pixel should cover the same whole number of screen pixels, with nearest-neighbour sampling.

Pebble and the scenery were generated with Google Gemini, then cut, reduced and recoloured by script. The MIT licence covers the code. If you want to use the art somewhere else, check Gemini's terms first.
