# Kelp widgets

A widget is one JSON file that says what to draw. It cannot run code, read files or see anything else on the PC. Kelp draws it as a tab in the island, on a dark panel that is 640 wide and 168 high. `0, 0` is the top left corner.

```json
{
  "kelp": 1,
  "id": "water",
  "name": "Water",
  "about": "One short sentence for the library.",
  "by": "Your name",
  "kind": "Health",
  "icon": "drop",
  "keep": { "glasses": 0, "goal": 8 },
  "let": [["left", "max(0, goal - glasses)"]],
  "show": [
    { "is": "text", "x": 0, "y": 30, "text": "{left} to go", "size": 26, "font": "sign" },
    { "is": "dot", "x": "20 + i * 40", "y": 84, "r": 14, "each": "goal", "colour": "{i < glasses ? 'mint' : 'line'}", "tap": { "set": { "glasses": "i + 1" } } }
  ]
}
```

`kind` is `Fun`, `Health`, `Time`, `Nature`, `Useful` or `Coding`. `id` is small letters, digits and dashes, and the file in the library has the same name.

## The parts

| Part | What it is |
| --- | --- |
| `keep` | Values the widget remembers between days: numbers, words or lists of them. Only these can change. |
| `let` | A list of pairs, a name and a sum, worked out from top to bottom for every picture. |
| `fetch` | Up to 4 public `https` addresses that answer with JSON, such as `{"g": {"url": "https://api.github.com/repos/{owner}/{repo}", "every": 900}}`. `every` is in seconds, 60 or more. The name then holds the answer: `g.stargazers_count`. It is empty until the answer is there. The host itself is fixed. No keys or passwords. |
| `sample` | An example answer for each `fetch`, shown in the library. Needed when there is a `fetch`. |
| `show` | What to draw, from back to front. Up to 200 things. |

## Sums and words

`x`, `y`, `w`, `h`, `r`, `x2`, `y2`, `size`, `round`, `thick`, `value`, `fade`, `when`, `each` and `cell` are numbers or sums in quotes: `"20 + i * 40"`. Everything in `set` and `let` is a sum too.

`text`, `colour`, `back`, `icon`, `move`, `font`, `align`, `say` and `hint` are words, with sums in curly brackets: `"{left} to go"`, `"{n > 3 ? 'gold' : 'mist'}"`. Words inside a sum go in single quotes.

Sums know `+ - * / %`, `== != < <= > >=`, `&& || !`, `a ? b : c`, brackets, `list[2]` and `thing.part`. `+` joins words. There is no list literal; keep an empty list in `keep`.

Functions: `min max abs floor ceil round sqrt sin cos pow mod(a, b)`, `rand(seed)` from 0 to 1 and always the same for one seed, `num(word)`, `len(x)`, `pad(n, 2)`, `fixed(n, 2)`, `group(n)` for 12,345, `upper lower`, `has(words or list, x)`, `word('a,b,c', i)` picks from a list in words, `part(text, start, length)`, `clock(seconds)` gives 1:05, `days('2026-01-01', today)`, `put(list, i, value)` gives a copy of a list with one place changed.

Time: `hour minute second weekday` (0 is Sunday) `day month year`, `today` as `2026-12-17`, `now` in seconds since 1970, and `t`, seconds that run smoothly. Use `t` only for real movement, because it redraws all the time. None of these can be used as your own names, nor can `i`.

## What can be drawn

Every thing has `is`, `x` and `y`. All of them take `colour`, `fade` (0 to 1), `when` (drawn only if it is not 0), `each` (draws it that many times, up to 200, with `i` counting from 0) and `tap`.

| `is` | Also needs | Can have |
| --- | --- | --- |
| `text` | `text`. `y` is the middle of the line | `size`, `font`: `text`, `bold`, `sign` (headlines) or `time` (digits), `align`: `left`, `centre` or `right`, `w`: the most it may take |
| `box` | `w`, `h`. `x, y` is its top left | `round`, `thick` (draws only the edge) |
| `dot` | `r`. `x, y` is its middle | |
| `ring` | `r`, `value` from 0 to 1 | `thick`, `back`: the colour of the rest |
| `bar` | `w`, `value` from 0 to 1 | `h`, `back`, `cell`: the size of a pixel, for a bar of pixels |
| `line` | `x2`, `y2` | `thick` |
| `icon` | `icon`. `x, y` is its middle | `size` |
| `pixels` | `rows`: words, one letter for each pixel, `.` for nothing | `cell`: the size of a pixel, `dyes`: `{"a": "#F2C6A0"}` |
| `pebble` | Pebble the otter, standing on `x, y` | `size` from 0.6 to 1.8 (1 is 86 high), `move`: `idle`, `wave`, `sleep`, `dance`, `groove`, `work`, `float`, `swim` or `phones` |
| `input` | `w`, `keep`: the name it changes. 34 high | `hint` |

Colours: `foam` (white), `mist` (grey text), `gold`, `orange` (one main button), `mint`, `coral`, `dark` (text on a light colour), `slate` (a card), `line` (a quiet button or the empty part of something), or `#RRGGBB`. The panel behind it is `#070B0A`.

Icons: `music-notes`, `tote`, `timer`, `robot`, `squares-four`, `microphone-slash`, `microphone`, `gear-six`, `skip-back`, `skip-forward`, `play`, `pause`, `speaker-high`, `speaker-slash`, `waves`, `check`, `x`, `minus`, `plus`, `magnifying-glass`, `link`, `code`, `file`, `file-pdf`, `folder`, `image`, `text-t`, `palette`, `push-pin`, `trash`, `copy`, `tray-arrow-down`, `coffee`, `moon`, `sun`, `cloud-fog`, `cloud-rain`, `cloud`, `cloud-snow`, `lightning`, `vinyl-record`, `paw-print`, `gauge`, `bell`, `terminal-window`, `arrow-counter-clockwise`, `battery-high`, `battery-charging`, `hourglass`, `arrow-up-right`, `arrows-left-right`, `folder-open`, `lock`, `power`, `caret-right`, `caret-left`, `caret-down`, `caret-up`, `dots-three`, `stop`, `clipboard-text`, `warning`, `info`, `paper-plane-tilt`, `export`, `spotify-logo`, `apple-podcasts-logo`, `discord-logo`, `game-controller`, `globe`, `heart`, `camera`, `selection-plus`, `monitor`, `bell-slash`, `aperture`, `images`, `star`, `drop`, `fire`, `book-open-text`, `barbell`, `leaf`, `calendar`, `map-pin`, `dice-five`, `target`, `smiley`, `rocket`, `chart-bar`, `clock`, `currency-circle-dollar`, `trophy`, `github-logo`, `puzzle-piece`, `magic-wand`, `download-simple`, `share-network`, `airplane-tilt`, `claude`, `openai`, `googlegemini`, `youtubemusic`, `forward-30`, `replay-10`.

`tap` is what a click does: `{"set": {"name": "sum"}}`, `{"open": "https://…"}`, `{"copy": "words"}` or `{"timer": "4m Black tea"}`. Give a thing that can be clicked a `say` with its name, for people who use a screen reader.

## What makes a good one

One idea, seen in a second. Big type for the one number that matters, quiet `mist` for the rest. Cards are `slate` boxes with `round` 16, 8 to 14 apart. Text is 11 or larger. Nothing leaves the 640 by 168. Buttons are at least 26 high. A pixel picture or Pebble gives it a face.
