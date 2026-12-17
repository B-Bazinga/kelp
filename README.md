# Kelp

A small island at the top of your Windows screen. It shows your music, timers, files, copies and coding agents, and opens when you click it. Pebble the sea otter lives there.

Free and open source (MIT). Written in Rust on native Windows graphics, with no web view, no account and no tracking.

![The open panel](design/mocks/03-island-open.png)

## Install

Run `KelpSetup.exe`. It is one file, about 4 MB, installs for your Windows account only and needs no administrator. Windows 10 or 11, 64-bit.

The installer is not signed yet, so Windows may show "Windows protected your PC". If you trust where you got the file, choose **More info**, then **Run anyway**.

To remove Kelp, use **Installed apps** in Windows settings. It takes its own lines back out of your agents' settings.

| Option | What it does |
|---|---|
| `/silent` | No window |
| `/dir "folder"` | Install somewhere else |
| `/desktop` | Add a desktop shortcut |
| `/nopath` | Do not add the `kelp` command to your PATH |
| `/nolaunch` | With `/silent`, do not start Kelp afterwards |
| `/uninstall` | Remove Kelp. Add `/purge` to remove settings and the Pouch too |

## Use

Click the island, or press `Alt+Shift+K`. `1` to `9` switch tabs and `Esc` closes it. Drag the icons in the open island to put the tabs in your own order, right-click one to take it out, and press the plus to add a widget. Right-click the tray icon for the rest.

| Tab | What is there |
|---|---|
| **Now** | Whatever is playing, from Spotify, a browser or any other player: cover, controls and a record you can scratch. Three visualizers, lyrics if you turn them on, and a volume slider for every app that makes sound. When nothing plays, it starts your player. Scenes behind the music, your own pictures too, and a new one for every song if you like |
| **Pouch** | Files dropped on the island, and clipboard history (on from the start; turn it off under **Settings, Pouch**) |
| **Time** | Focus rounds, countdowns, stopwatches and alarms. Type `25m tea` or `at 17:30` |
| **Agents** | What your coding agents are doing, their questions, and how much of your Claude and Codex plans is left |
| **Home** | Clock, weather, to-dos |
| **Widgets** | Anything you add under **Settings, Widgets**: from the library, from a file, or made by Claude Code from one sentence |

In a terminal: `kelp open`, `kelp timer 25m tea`, `kelp settings`, `kelp quit`.

### Agents

Connect them under **Settings, Agents**. Kelp shows the exact change before it writes anything and keeps a copy of the old file.

| Agent | Sessions in your terminal | Sessions started from Kelp |
|---|---|---|
| Claude Code | Progress, and answer permission questions | Yes, through an adapter that `npx` downloads the first time |
| Codex | The same, after you run `/hooks` once in Codex and approve them | Yes, through an adapter that `npx` downloads the first time |
| Gemini CLI | Progress only | Yes |
| OpenCode | No | Yes |

Kelp never approves anything by itself. If Kelp is closed, agents ask in the terminal as usual.

### Widgets

A widget is one JSON file that says what to draw. It cannot run code or read files. [widgets/FORMAT.md](widgets/FORMAT.md) is the whole format, and the library is the rest of that folder. To add one to the library, put its file there and open a pull request; **Send it to the library** on the website does that for you. GitHub checks it, and adds it to the index once it is merged. `python tooling/widgets.py` does the same on your PC.

## Privacy

Everything stays on your PC, in `%APPDATA%\Kelp`. The Pouch and clipboard history are locked to your Windows account. Kelp goes online for lyrics (title and artist, to lrclib.net), weather (your place, to open-meteo.com), widgets that name an address, and **Look for new ones** in the widget library. Nothing of that happens until you turn it on, add it or press it. The plan meters ask the `claude` and `codex` programs on your PC, which ask their own services. They never read your sign-in files.

## Build

Needs Rust with the MSVC tools, and Git Bash.

```sh
cargo test --workspace     # tests
bash tooling/build.sh      # dist/KelpSetup.exe
bash tooling/shots.sh out  # a picture of every view
```

| Folder | What is in it |
|---|---|
| `crates/kelp-core` | Rules and data: priorities, timers, springs, agents. No Windows code |
| `crates/kelp-ui` | Window, drawing, widgets, screen reader support |
| `crates/kelp` | The app |
| `crates/kelp-link`, `crates/kelp-cli` | The private pipe, and the `kelp` command |
| `crates/kelp-setup` | Installer and uninstaller |
| `widgets` | The widget library and its format |

### The website

`site/` holds the landing page and the guide (React, built to plain files in `site/dist`). `node check-widgets.mjs` there checks that the page reads every widget the way the app does. `npm run build` also copies the installer from `dist/`. The address of the repository is in one place, `site/src/config.ts`; the star count next to the GitHub logo reads it live and shows up once the repository is public.

[docs/PRD.md](docs/PRD.md) says what Kelp is for, what is built and what is not. [design.md](design.md) says how it should look and move.

## Licence

Code: [MIT](LICENSE). Fonts, icons and libraries: [THIRD-PARTY.txt](THIRD-PARTY.txt). Pebble and the scenery were generated with Gemini; check its terms before reusing them elsewhere.
