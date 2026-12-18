<p align="center">
  <img src="docs/images/banner.gif" width="960" alt="Pebble the sea otter floats on its back in a quiet cove, under a small black island that shows the song playing">
</p>

<p align="center">
  <a href="https://github.com/B-Bazinga/kelp/releases/latest/download/KelpSetup.exe"><img src="https://img.shields.io/badge/Download_for_Windows-FF5A1F?style=for-the-badge" alt="Download for Windows"></a>
  <a href="https://kelp-island.vercel.app"><img src="https://img.shields.io/badge/Website-0E4A3B?style=for-the-badge" alt="Website"></a>
  <a href="https://kelp-island.vercel.app/docs/"><img src="https://img.shields.io/badge/Guide-0E4A3B?style=for-the-badge" alt="Guide"></a>
</p>

<p align="center">
  <a href="https://github.com/B-Bazinga/kelp/actions/workflows/check.yml"><img src="https://github.com/B-Bazinga/kelp/actions/workflows/check.yml/badge.svg" alt="Checks"></a>
  <a href="https://github.com/B-Bazinga/kelp/releases"><img src="https://img.shields.io/github/v/release/B-Bazinga/kelp?color=E2AE2E" alt="Newest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-7FD6A8" alt="MIT licence"></a>
</p>

<img src="docs/images/icon.png" width="104" align="left" alt="The icon of Kelp: Pebble holding a pebble">

Sea otters wrap themselves in kelp so they don't drift while they rest. **Kelp** does that for your day: a small island at the top of your screen holds your music, files, timers and coding agents, and opens when you click it. Pebble the sea otter lives there.

It is written from scratch in Rust on native Windows graphics. No web view, no account, no tracking.

<br clear="left">

## What it does

<table>
<tr>
<td width="50%"><img src="site/src/art/doc_music.webp" alt="A record turning beside its sleeve, in front of a pixel sunset"><br><b>Music</b><br>Spotify, a browser tab or any other player. Close its window and it plays on, with the controls in the island. Scratch the record, pick a scene, and follow the lyrics.</td>
<td width="50%"><img src="site/src/art/doc_agents.webp" alt="Claude Code asks to run a command, with Allow and Deny"><br><b>Agents</b><br>Claude Code, Codex and Gemini CLI report in. Answer their questions from the island, and see how much of your plan is left.</td>
</tr>
<tr>
<td><img src="site/src/art/doc_pouch.webp" alt="Files, text, a link and code in one row"><br><b>Pouch</b><br>Drop files on the island and drag them out somewhere else. Everything you copied is in there too. Pin what matters, and clear the rest section by section.</td>
<td><img src="site/src/art/doc_time.webp" alt="Pebble floats on the water level of a timer"><br><b>Time</b><br>Type <code>25m tea</code> or <code>at 17:30</code>. The water drops as you work, and Pebble rides it down.</td>
</tr>
<tr>
<td><img src="site/src/art/doc_camera.webp" alt="Buttons for a part of the screen, the whole screen and a photo"><br><b>Camera</b><br>A part of the screen, all of it, or a photo. It lands in the Pouch and on the clipboard.</td>
<td><img src="site/src/art/doc_widgets.webp" alt="A habit tracker in the island"><br><b>Widgets</b><br>Fourteen to choose from. Each is one small file, so you can make your own, or have Claude Code write it.</td>
</tr>
</table>

## <img src="docs/images/pebble-wave.gif" height="72" align="right" alt=""> Install

1. Download [**KelpSetup.exe**](https://github.com/B-Bazinga/kelp/releases/latest/download/KelpSetup.exe). It is one file, 4.4 MB, for 64-bit Windows 10 and 11.
2. Open it. It installs for your Windows account only and needs no administrator.
3. Press <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>K</kbd>, or click the island.

The installer is not signed yet, so Windows may say "Windows protected your PC". Choose **More info**, then **Run anyway**. Or [build it yourself](CONTRIBUTING.md#build).

**Mac and Linux** are coming soon.

<details>
<summary>Options for the installer, and how to remove Kelp</summary>

To remove it, use **Installed apps** in Windows settings. Kelp takes its own lines back out of your agents' settings.

| Option | What it does |
|---|---|
| `/silent` | No window |
| `/dir "folder"` | Install somewhere else |
| `/desktop` | Add a desktop shortcut |
| `/nopath` | Do not add the `kelp` command to your PATH |
| `/nolaunch` | With `/silent`, do not start Kelp afterwards |
| `/uninstall` | Remove Kelp. Add `/purge` to remove settings and the Pouch too |

</details>

## <img src="docs/images/pebble-phones.gif" height="76" align="right" alt=""> Use

| Press | To |
|---|---|
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>K</kbd> | Open the island |
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>V</kbd> | Open the Pouch, anywhere |
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>S</kbd> | Take a screenshot |
| <kbd>1</kbd> to <kbd>9</kbd> | Switch tabs |
| <kbd>Esc</kbd> | Go back, or close |

Drag the icons in the open island into your own order. Right-click one to take it out, and press the plus to add a widget. In a terminal, `kelp timer 25m tea` works too. The [guide](https://kelp-island.vercel.app/docs/) has the rest.

## <img src="docs/images/pebble-work.gif" height="72" align="right" alt=""> Coding agents

Connect them under **Settings, Agents**. Kelp shows the exact change before it writes anything, and keeps a copy of the old file. It never approves anything by itself. When Kelp is closed, agents ask in the terminal as usual.

| Agent | Sessions in your terminal | Sessions started from Kelp |
|---|---|---|
| Claude Code | Progress, and answer its questions | Yes, through an adapter that `npx` downloads the first time |
| Codex | The same, after you run `/hooks` once in Codex and approve them | Yes, through an adapter that `npx` downloads the first time |
| Gemini CLI | Progress only | Yes |
| OpenCode | No | Yes |

Codex hooks, and the adapters for Claude and Codex, have only been tested against stand-ins so far. If you use them, [tell us how it went](https://github.com/B-Bazinga/kelp/issues).

## <img src="docs/images/pebble-sleep.gif" height="58" align="right" alt=""> Light enough to forget

| 11 MB | 0.04% | 0.2 s | 4.4 MB |
|:---:|:---:|:---:|:---:|
| memory at rest | processor at rest | from click to on screen | the whole installer |

Measured on one laptop. [How, and the rest of the numbers](docs/PERFORMANCE.md).

## Privacy

Everything stays on your PC, in `%APPDATA%\Kelp`. The Pouch and the clipboard history are locked to your Windows account.

Kelp goes online for lyrics (title and artist, to lrclib.net), weather (your place, to open-meteo.com), widgets that name an address, and **Look for new ones** in the widget library. None of that happens until you turn it on, add it or press it. The plan meters ask the `claude` and `codex` programs on your PC, which ask their own services. Kelp never reads your sign-in files.

## <img src="docs/images/pebble-groove.gif" height="76" align="right" alt=""> Join in

The easiest first step is a widget: one JSON file, no Rust. [The format](widgets/FORMAT.md) fits on a page, and **Send it to the library** on the [website](https://kelp-island.vercel.app/#widgets) opens the pull request for you.

For everything else, start with [CONTRIBUTING.md](CONTRIBUTING.md). [How it is put together](docs/ARCHITECTURE.md) and [how it should look](docs/DESIGN.md) are written down too.

## Licence

The code is [MIT](LICENSE). Fonts, icons and libraries keep [their own licences](THIRD-PARTY.txt). Pebble and the scenery were generated with Gemini; [read this](assets/README.md) before using them elsewhere.

<p align="center"><img src="docs/images/pebble-swim.gif" width="160" alt="Pebble swims off"></p>
