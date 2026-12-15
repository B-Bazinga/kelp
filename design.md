# Kelp: Design

**Status:** built in 0.1, third draft · **Date:** 15 December 2026 · Pairs with [docs/PRD.md](docs/PRD.md)

Part 1 is the shared identity. Part 2 is the app. Part 3 is the landing page. Part 4 is the research behind it.

---

# Part 1: Identity

## The idea

**A sea otter at the top of your screen, holding your things.**

Sea otters float on their backs, which makes them pill-shaped. They carry a favourite pebble, keep food in a pouch, and wrap themselves in kelp so they don't drift. That gives the product its name, its character, its file shelf and its shape from one true story.

The place is a Pacific kelp forest on a foggy morning. Every colour comes from something you would see there.

**How it should feel:** calm, buoyant, quick. Things bob and settle. Nothing flashes.

## Colour

| Token | Hex | From | Used for |
|---|---|---|---|
| `fog` | `#DCE8DF` | Coastal fog | Page ground above the water |
| `foam` | `#F4F8F1` | Sea foam | Cards on light, text on dark |
| `ink` | `#0C1F1A` | Wet rock | Text on light |
| `moss` | `#3F5A50` | Tide-pool moss | Secondary text on light |
| `forest` | `#0E4A3B` | Sunlit water | Ground just below the surface |
| `forest-2` | `#155B49` | Water with light in it | Timer water, controls on `forest` |
| `abyss` | `#062A23` | Deep water | Deepest ground, footer |
| `gold` | `#E2AE2E` | Kelp blade | Progress, focus, highlights |
| `garibaldi` | `#FF5A1F` | Garibaldi fish | The one main action, and "needs you" |
| `slate` | `#070B0A` | Wet slate | The island itself |
| `slate-2` | `#141C1A` | | Raised surface in the island |
| `slate-3` | `#202B28` | | Hover and pressed |
| `mist` | `#9DB3A9` | | Secondary text in the island |
| `mint` | `#7FD6A8` | Sea lettuce | Done, success |
| `coral` | `#FF8C66` | Cup coral | Error text in the island |

### Rules

- **Orange is rationed.** One orange thing per view: the main button, or the item that needs you.
- **Never orange text on fog.** It measures 2.5:1. Orange is a fill with `ink` text on top (5.5:1).
- No purple, no bright blue, no neon. WinFloat owns black, sky blue and lime.

Measured contrast: `ink` on `fog` 13.6, `moss` on `fog` 6.0, `foam` on `forest` 9.5, `foam` on `forest-2` 7.4, `ink` on `gold` 8.4, `gold` on `forest` 5.0, `mist` on `slate-2` 7.8, `ink` on `garibaldi` 5.5. All pass 4.5:1.

## Type

| Role | Face | Why |
|---|---|---|
| **Display** | **National Park** 700 to 800 | Drawn from the routed wooden signs in US national parks. Rounded cutter ends, sturdy, outdoorsy. Right for a coastal reserve and rare in software. |
| **Text and interface** | **Hanken Grotesk** 400 to 700 | Quiet, open shapes, clear at 12 px. |
| **Time and codes** | **Martian Mono** 400 to 600 | Digits never shift as they count. |

All three are on Google Fonts under the Open Font License, so they can be bundled.

| Step | Size / line | Use |
|---|---|---|
| Sign | 160 / 0.98 | Landing hero. Tighter than this and the "y" hits the "f" below it. |
| Sign small | 112 to 120 / 0.9 | Agents and closing headlines |
| Title | 72 / 0.95 | Section heading |
| Heading | 32 / 1.1 | Card heading |
| Lead | 21 / 1.45 | Intro text |
| Body | 17 / 1.55 | Page text |
| UI | 13 / 1.35 | Island text |
| UI small | 11.5 / 1.3 | Island secondary, never smaller |

No pixel font. The pixels belong to Pebble and the scenery, which keeps them special and keeps the text readable.

## Pebble

A small chubby sea otter with a kelp sash and a grey pebble. Pixel art in the style of a 2D platformer.

| State | When | Frames | Speed |
|---|---|---|---|
| `idle` | Open, nothing happening | 4 | 3 fps |
| `walk` | Moving between places, website | 4 | 8 fps |
| `wave` | First launch, greeting | 4 | 6 fps |
| `sleep` | Rest, longer than a minute | 4 | 2 fps |
| `float` | On the waterline: hero, timers | 4 | 2 fps |
| `music` | Audio playing | 4 | Follows the beat, about 4 fps |
| `working` | Agent thinking or working | 4 | 6 fps |
| `waiting` | Something needs you | 4 | 3 fps |
| `celebrate` | Timer or agent finished | 4 | 8 fps, plays once |
| `dance` | Beside the record while it plays | 4 | 5 fps |
| `dj` | Music section of the website | 4 | 6 fps |
| `catch` | A file lands in the Pouch | 4 | 5 fps |
| `swim` | Follows you down the website | 4 | 8 fps |

**Rules**

- Scale by whole numbers only, with nearest-neighbour sampling. Never stretch. The one rotation allowed is a tilt of up to 22° while swimming.
- Pebble moves in steps. The interface around it moves smoothly. Do not mix the two.
- Pebble never carries information alone. There is always a word or icon beside it.
- Stops on a still frame in the Still level or with reduced motion.

**Sea life:** garibaldi, jellyfish, turtle and harbour seal live on the website only. They pass behind content and never carry meaning.

**Day and night:** `cove_clear` and `night_cove` share one composition, so fading between them makes night fall. On the website, clicking the sun does it.

Files: [`assets/`](assets/README.md). Art was generated with Gemini and cut into frames by [`tooling/slice_sprites.py`](tooling/slice_sprites.py). Say so in the public repository too.

## Voice

Plain, warm, short. Say what happened and what to do.

| Write | Not |
|---|---|
| Claude needs an answer | Action required |
| Tea is ready | Timer completed successfully |
| Nothing copied yet. Copy something and it lands here. | No items found |

---

# Part 2: The app

## The four sizes

Sizes in effective pixels at 100% scaling. The shape hangs from the top edge of the screen with small inverted corners where it meets the edge, so it looks grown from the bezel instead of pasted on top.

| Size | Width × height | Bottom radius | Shows |
|---|---|---|---|
| **Rest** | 132 × 30 | 15 | Pebble asleep, and the time |
| **Glance** | 220 to 380 × 38 | 19 | One activity: icon or art, text, value |
| **Split** | Glance, 8 gap, 38 circle | 19 | Main activity plus the second one |
| **Open** | 680 × 236 | 32 | Full panel |

- Width follows content but moves in 8 px steps, so a ticking number cannot make the pill jitter.
- Inner corners are the outer radius minus the padding. Nested corners stay parallel.
- No border on dark wallpapers; a 1 px `foam` line at 8% opacity keeps the edge visible.

## Open panel

Three zones, always in the same place:

```
┌──────────────────────────────────────────────────────────────┐
│ ● ● ● ● ●   tabs                        mic  battery  settings │  36
├───────────────────────────────────────────┬──────────────────┤
│                                           │                  │
│   Main: what you came for                 │  Side: what      │  184
│                                           │  else is going on│
└───────────────────────────────────────────┴──────────────────┘
```

Tabs: **Now**, **Pouch**, **Time**, **Agents**, **Home**. Opens on whichever tab matches the current activity. `Ctrl+1` to `Ctrl+5` switch, `Esc` steps back.

| Screen | Layout | Key detail |
|---|---|---|
| **Now** | Record player, title, seek bar, controls. Lyrics and Pebble on the side. | See the record player below |
| **Pouch** | Files and copies in one row of tiles, filters above | Tiles lean toward the pointer while dragging; the row opens a gap |
| **Time** | Large Martian Mono countdown, presets, running timers | Progress is the waterline: the panel drains as time passes |
| **Agents** | One row per agent: state, summary, time | The waiting agent expands with its question and buttons |
| **Home** | Clock, weather, to-dos | Arranging widgets comes later |

### The record player

The playing song is a record. Its label is the album cover.

- **One object.** The small record in the pill travels and grows into the big one. It is never swapped.
- **It has weight.** Pause and it slows to a stop. Play and it takes a moment to reach speed.
- **The tonearm tells the time.** It lifts on pause and moves towards the label as the song plays.
- **Scratch it.** Drag the record and it follows your hand.
- **Skipping** slides the old record out and the next one in, in the direction you pressed.
- The light on the vinyl stays still while the record turns. That is what makes it look real.

| Visualizer | What the sound does |
|---|---|
| **Ring** (default) | Gold ticks stand up around the record |
| **Tide** | Loud parts lift a water level across the panel |
| **Kelp** | Each stalk is one band of sound. Stalks stay short under the buttons so they remain readable. |

In Light the record turns and the visualizer rests. In Still nothing moves, and the progress bar carries the position.

### Agent question

The signature moment. When an agent needs you:

1. The pill grows to Glance with an orange dot and "Claude needs an answer". Pebble raises a paw.
2. Opening shows the question, the full command if there is one, and the choices.
3. Choose, or type a reply. The pill shrinks back and the agent continues.

Approving a command takes a deliberate press, because the first click after opening is ignored for 400 ms. `Enter` never approves.

### Focus timer waterline

As a timer runs, a `forest-2` water level falls inside the panel, with one `gold` line at the surface. Pebble floats on that line and rides it down. At zero, Pebble is left standing on the bottom holding the pebble up. In Glance, the same idea is a thin gold line along the bottom edge.

## Motion

One spring system, so everything feels like the same material.

| Name | Stiffness | Damping ratio | Use |
|---|---|---|---|
| `surface` | 380 | 0.72 | Pill growing and opening. A slight overshoot, like something bobbing up. |
| `settle` | 520 | 1.0 | Closing. No bounce, because leaving should be quick. |
| `nudge` | 900 | 0.6 | Press, drop, small reactions |
| `drift` | 60 | 0.9 | Slow things: water level, record speed, nightfall |

These numbers are the ones in [`springs.js`](design/prototype/springs.js), and the app uses the same ones.

- **Shape first, content second.** Content fades in over 120 ms once the shape is 60% open. It fades out over 70 ms before closing.
- **Shared elements travel.** The record in Glance is the same object as the record in Open. It grows; it does not cross-fade.
- **Always interruptible.** A reversed spring keeps its current speed.
- Text is never scaled. It is re-laid out at its real size and faded.
- Hover delay 120 ms to open, 350 ms to close.

| Level | What changes |
|---|---|
| Full | Everything |
| Light | The record turns and transitions stay. Visualizers rest, Pebble holds still in the closed island. |
| Still | No movement. Sizes change at once with an 80 ms fade. |

## States every screen needs

Empty, loading, error, offline, long text, and right-to-left. The app has empty, loading, error and long-text states; right-to-left is not done.

## Accessibility

- Focus ring: 2 px `gold`, 2 px gap.
- Targets at least 32 × 32 in the island.
- High contrast mode uses system colours and drops all scenery. **Not built yet.**
- Announcements are polite and happen once. A ticking timer is never read out repeatedly.

---

# Part 3: The landing page

## Concept: one dive

The page is a descent. You start in the fog above the water, cross the waterline, and go down through the kelp to the sea floor. The ground colour deepens as you scroll, with two deliberate breaks (see the table).

**The page's own navigation is a working Kelp.** It sits at the top centre like the real app and reacts to where you are: it plays music in the music section, shows a timer in the timer section, asks a question in the agents section. Visitors learn the product by scrolling.

## Sections

| # | Depth | Section | Content | Interaction |
|---|---|---|---|---|
| 1 | Surface | **Hero** | "Keep your day afloat." One line, download button, source link. Letters bob on the swell, Pebble floats at the waterline. | Click the sun for night. Click Pebble. |
| 2 | −4 m | **What it is** | The four sizes, shown as one shape changing | Pick a size, or watch it cycle |
| 3 | −8 m | **Music** | A very large record over swaying kelp, DJ Pebble | Play the tune, scratch the record, change visualizer |
| 4 | −12 m | **Pouch** | Files and copies on the darkest ground | Drag a file onto the island; Pebble catches it |
| 5 | −16 m | **Agents** | The question moment, full width | Answer the question; Pebble celebrates |
| 6 | −24 m | **Time** | The section itself drains as a demo timer runs | Pick 5, 25 or 50. Move through the water to make waves. |
| 7 | −32 m | **Weight** | Targets now, real benchmark numbers after the first release, over the cove at night | Link to the raw results |
| 8 | Sea floor | **Free, open and yours** | Licence, download, links, Pebble asleep | Click Pebble to wake it |

Two sections break the descent on purpose: **Agents** is solid `gold`, so the key feature is the brightest thing on the page, and **Time** goes back to `fog` so its water level has something to fall through.

### Copy

- **Headline:** Keep your day afloat.
- **Lead:** A free dynamic island for Windows. It holds your music, files, timers and coding agents at the top of your screen.
- **Main button:** Download for Windows
- **Second link:** Read the source
- **Agents:** "Your agent has a question." Answer it without finding the terminal.
- **Weight:** shows measured figures only. Until they exist, the section shows the targets and calls them targets.

No invented reviews, user counts or logos.

## Layout

- 1440 design width, 12 columns, 80 px margins, 24 px gutters. Breakpoints at 1024, 768 and 390.
- One idea per screen. Neighbouring sections never share a layout.
- Hero type sits in the empty sky. Scenery stays at the edges and below.
- On phones: the island stays, the scenery crops to its centre, demos become tap-through.

## Motion on the page

- **Pebble makes the whole trip.** One otter swims from section to section as you scroll and takes up a job in each: floating, dancing at the decks, catching paper, asking for an answer, sleeping.
- **Crossing the waterline** is the one big moment. The surface line passes up the screen, and the palette changes from light to dark with it.
- No cards fading in on scroll, no hijacked scrolling, no parallax on text.
- With reduced motion nothing drifts, the record is still and Pebble is simply there in each section. Every control still works.

## Build and weight

Astro with plain CSS and small islands of script. Targets: under 900 KB on first load, largest paint under 1.8 s on a mid-range laptop, no layout shift. Scenes ship as small indexed PNGs scaled up by the browser, which is why pixel art is cheap here.

---

# Part 4: Research

Looked at on 15 December 2026. These are takeaways, not copies.

### Taste Skill

From [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill), version 2.5.1. I read its rules; it is not installed.

| Rule taken | Where it shows up |
|---|---|
| Software pages lead with the product's own interface, live | The navigation is a working island |
| One section per screen, and no structure used twice | Section table above |
| One or two big moments; nothing else moves on scroll | The waterline |
| No violet, no invented quotes or figures | Colour and copy rules |

**Where I differ:** it bans overshoot. Kelp's opening spring overshoots slightly because buoyancy is the idea.

### X

Searched popular posts on landing pages, web design and pixel art.

- **One saturated ground beats a neutral one.** The posts that stood out used a single deep colour edge to edge: burgundy, teal, orange. Kelp uses bottle green.
- **One hero object overlapping very large type.** Kelp uses Pebble at the waterline, in front of the headline.
- **Pixel scenes cut through the water** have far more depth than flat pixel skies. This led to the waterline.
- **Black with a glowing shape** was the most repeated look, so Kelp avoids it.

### Galleries

I found no dedicated "Rate My Portfolio" or "Rate My Landing Pages" design gallery by search, so I used the closest equivalents.

| Source | Takeaway |
|---|---|
| [Recent](https://recent.design/) (formerly Godly) | Tactile single objects, and small surprises in the interface itself |
| [Land-book](https://land-book.com/) | App pages win with one bold colour field and product cards breaking its edge |
| [One Page Love](https://onepagelove.com/genre/app) | A personal, specific voice stands out more than polish |

If you had specific sites in mind, send the links and I will add them.

### WinFloat

Strong: pixel birds, a real demo in the hero, short headlines, a hidden mini-game. Kelp keeps the spirit of a character and playable demos. It deliberately differs in palette, typeface, animal, scenery, page structure and wording.

---

# Mocks

On the local Doop canvas, with exported images in [`design/mocks/`](design/mocks).

| Mock | Shows |
|---|---|
| `01-landing` | Full landing page at 1440 |
| `02-island-states` | Rest, Glance, Split and every activity |
| `03-island-open` | Now, Pouch, Time, Agents |
| `04-pebble` | Mascot states |
| `05-music-and-home` | Record player with Ring, Tide and Kelp; Home tab |
| `06-first-launch-and-settings` | First launch with Pebble on and off; music settings |
| `07-art-board` | New Pebble states, sea life, day and night |

Not mocked yet: the other settings pages, empty and error states, high contrast, and the light-wallpaper edge case.

## Prototypes

Two working pages. Each is one file that opens with a double click.

| File | What to try |
|---|---|
| [`island.html`](design/prototype/dist/island.html) | Click the pill. Scratch the record. Drag the picture onto the island. Answer the agent. Turn on slow motion and change your mind halfway. |
| [`landing.html`](design/prototype/dist/landing.html) | Scroll slowly. Click the sun. Drag a file. Stir the water. |

They are drawings that move, not the app: the song, the agent and the files are pretend. The tune is original, generated in the browser. Rebuild with `python design/prototype/build.py`.

Artists, songs, lyrics, file names and tasks in the mocks are invented placeholders.

# Approved

The otter, the name Kelp, the kelp-forest world, the overall look. Still welcome: any change you want after trying the prototypes.
