# Kelp: Product Requirements

**Status:** 0.1 built, third draft · **Date:** 15 December 2026 · **Name:** Kelp

> Sea otters wrap themselves in kelp so they don't drift while they rest.
> Kelp does that for your desktop: it holds your music, files, copies, timers and agents at the top of the screen so you don't have to go looking for them.

## 1. Summary

Kelp is a free, open-source dynamic island for Windows 10 and 11. A small pill sits at the top centre of the screen. It shows what is happening now, opens into a full panel when you need it, and gets out of the way when you don't.

It is written from scratch in Rust on native Windows graphics. The closest reference product, [WinFloat](https://www.winfloat.com/), is closed source, costs money and needs an account. Kelp needs neither payment nor sign-in, and it publishes its own performance numbers.

### Goals

1. Cover everything WinFloat does that people use daily, plus the gaps listed in section 6.
2. Stay small enough that nobody asks whether it slows their PC down.
3. Feel designed: every state change is one continuous, interruptible movement.
4. Stand up as a resume project: readable architecture, tests, published benchmarks, real releases.

### Not goals for 1.0

- macOS or Linux versions
- Accounts, cloud sync, payments or telemetry
- Replacing the Windows taskbar or Start menu
- A chat assistant inside the island

## 2. Who it is for

| Person | What they do all day | What Kelp gives them |
|---|---|---|
| **Developer with coding agents** | Runs Claude Code, Codex or Gemini CLI and forgets to check on them | Sees when an agent is waiting, and answers from the island |
| **Student or focused worker** | Studies with music and timers, usually on one laptop screen | Timer and lyrics in view without switching windows |
| **Creator** | Moves files, colours and text between apps | File shelf, clipboard history, colour picker |
| **Customiser** | Installs Rainmeter and Windhawk for fun | Themes, widgets, and a plugin API |

## 3. What WinFloat does today

Taken from its landing page, setup guide, FAQ and feature guides on 15 December 2026. I did not install or inspect the app, so anything it does not document publicly is missing here.

| Area | Documented behaviour |
|---|---|
| **Island** | Top centre. Opens on click, or on hover by setting. Can hide when an app goes full screen. A shortcut hides it. |
| **Music** | Reads whatever is playing (Spotify, YouTube). Cover, title, artist, seek bar, previous, play, next, volume. Synced lyrics. Video subtitles option. Blurred cover backdrop. Track change notices. |
| **Volume mixer** | Volume per app and output device choice. |
| **Clipboard** | History with Links, Text, Code, Images, Colours and Files tabs. Search, pin, multi-select. Pause saving. Private items encrypted behind a 6-digit PIN. Items expire after 30 days unless pinned, archived or private. |
| **File tray** | Drop a file on the island, drag it out somewhere else. |
| **Timers** | Focus timer (25 minutes by default), countdown, alarm. Nine background sounds that can fade out with the timer. Analog, digital or word clock. |
| **Launcher** | `Alt+Space`. Apps, files through Windows Search, sums, system actions. Up to 10 pinned apps, aliases, excluded folders, run as administrator, copy path. |
| **Coding agents** | Local MCP server. Claude Code, Codex, Gemini CLI and Factory Droid each appear as a pixel animal with Thinking, Working, Waiting, Done or Error. View only: you go back to the terminal to answer. |
| **Home widgets** | Drag to arrange: focus, calendar, clock, word clock, digital clock, weather, system. |
| **Today page** | Tasks, notepad, focus timer, events, CPU and RAM. |
| **Other** | Camera (photo and video), translation, light and dark themes, 17 languages, four performance levels, battery level. |
| **Business model** | $10 launch price ($29 list), one payment, 2 PCs. Email sign-in required to use the app. |

### Where it leaves room

- **Agents are view-only.** You see "Waiting", then still have to find the terminal.
- **An account is required** for an app that otherwise works offline.
- **"Will it slow my PC down?" is answered without a number.** No memory, CPU or battery figures are published.
- **No notifications, calls or microphone status** are mentioned.
- **No multi-monitor behaviour** is documented.
- **No plugins or extension points** are mentioned.
- **No accessibility statement** beyond a reduced-motion level.

## 4. Other projects

Checked on GitHub, 15 December 2026.

| Project | Language | Stars | Licence | Note |
|---|---|---|---|---|
| [DynamicWin](https://github.com/FlorianButz/DynamicWin) | C# | 673 | CC-BY-SA-4.0 | Best known. Last push October 2025. |
| [Atoll](https://github.com/Fuwni/dynamic-island-windows) | C# | 196 | MIT | Active. Lyrics, live activities, OCR screenshots, AI chat, characters. |
| [WinLand](https://github.com/luolangaga/WinLand) | C# | 94 | none stated | WinUI 3, plugin marketplace. |
| [Dynamic Island for Windows](https://github.com/devcode90/Dynamic-Island-for-Windows) | C++ | 77 | MIT | Windhawk mod. |

The field is busy, so "free and open source" alone is not a reason to pick Kelp. Three things are:

1. **Agents you can answer**, not just watch.
2. **Published performance**, measured on every release and failing the build when it regresses.
3. **Craft**: motion, typography and a character that make it worth keeping on screen.

## 5. Core requirements

Priority: **P0** ships in the first public release, **P1** by 1.0, **P2** after.

### What 0.1 has, and what it lacks

| Area | Built | Not built yet |
|---|---|---|
| Island | Four sizes, interruptible springs, click-through, hiding for full-screen apps, left, centre or right, click, hover or shortcut | Per-app rules (ISL-6), several monitors (ISL-8), adjustable offset and hover delay |
| Music | Everything in 5.2 | Output device switch (part of MUS-6); saving lyrics between runs |
| Pouch | Drop in, drag out, search, filters, pins, expiry, skipped apps, pausing, password-manager copies ignored | Windows Hello (PCH-7), most quick actions (PCH-8) |
| Time | Everything in TIM-1 to TIM-4 | Ambient sounds, Do Not Disturb |
| Agents | Hooks for Claude Code, Codex and Gemini CLI; ACP sessions for all four; answering; jump to terminal; what is left of the Claude and Codex plans | `kelp run`, helpers grouped under a parent, typed replies to terminal sessions |
| Home | Clock, weather, to-dos, microphone and battery status | Calendar, notes |
| Widgets | Everything in 5.7a | Ratings, updates to widgets already added |
| Pebble, motion | All P0 and P1 items | Sprite packs |
| Accessibility | Keyboard, screen readers, text contrast, reduced motion | High contrast colours, Windows text size |
| Other | Installer, uninstaller, `kelp` command, live performance figures | Launcher, notifications, device moments, CI benchmarks, settings import and export |

### 5.1 The island

| ID | Requirement | Priority |
|---|---|---|
| ISL-1 | Four sizes: **Rest** (tiny pill), **Glance** (one live activity), **Split** (two activities, main pill plus a round satellite), **Open** (full panel). | P0 |
| ISL-2 | Opens on click by default; hover-to-open with adjustable delay is a setting. | P0 |
| ISL-3 | Every transition can be interrupted and reversed mid-movement without a jump. | P0 |
| ISL-4 | Never takes keyboard focus unless the user clicks into a text field or uses a shortcut. | P0 |
| ISL-5 | Clicks outside the visible shape pass through to the window below. | P0 |
| ISL-6 | Hides for full-screen apps, games and presentations. Per-app rules: show, hide, or Rest only. | P0 |
| ISL-7 | Correct at 100 to 300% scaling and when moved between monitors with different scaling. | P0 |
| ISL-8 | Choose one monitor, all monitors, or follow the active window. | P1 |
| ISL-9 | Dock to top centre, top left or top right, with an adjustable offset. | P1 |
| ISL-10 | Priority rules decide what shows when several things happen at once (section 5.10). | P0 |

### 5.2 Music

| ID | Requirement | Priority |
|---|---|---|
| MUS-1 | Read and control any app that reports to Windows media controls: cover, title, artist, position, previous, play or pause, next, seek. | P0 |
| MUS-2 | Switch between several players. | P0 |
| MUS-3 | Accent colour taken from the cover, adjusted to stay readable. | P0 |
| MUS-4 | Synced lyrics, cached locally. Off until the user turns them on, because the track name is sent to a lyrics service. | P1 |
| MUS-5 | Real audio-reactive bars in Glance, off in Light and Still. | P0 |
| MUS-7 | **Record player.** The playing song is a vinyl record with its cover as the label. It spins while music plays, slows down on pause, and the tonearm follows the song. | P0 |
| MUS-8 | Grab the record to scratch it. Apps that report through Windows media controls only accept a seek, so this moves the position; Kelp does not alter their sound. | P1 |
| MUS-9 | Three visualizers drawn from the real system sound: **Ring**, **Tide**, **Kelp**. Cover instead of record is a setting. | P0 for Ring, P1 for the others |
| MUS-6 | Per-app volume mixer and output device switch. | P1 |

### 5.3 Pouch: files and clipboard

Otters keep things in a pouch. Files and copies live in one place here, instead of two.

| ID | Requirement | Priority |
|---|---|---|
| PCH-1 | Drop files, folders, images, text or links on the island. Drag them out one at a time or all at once. | P0 |
| PCH-2 | Dragging a file near the top of the screen opens the island as a drop target. | P0 |
| PCH-3 | Clipboard history for text, code, links, images, colours and files, with search and filters. | P0 |
| PCH-4 | Pin items. Unpinned items expire (default 30 days). | P0 |
| PCH-5 | Respect the Windows flags that password managers set to exclude copies from history. | P0 |
| PCH-6 | Pause recording, and exclude chosen apps. | P0 |
| PCH-7 | Private items locked with Windows Hello. | P1 |
| PCH-8 | Quick actions on an item: copy as plain text, open link, convert a colour, resize or convert an image, zip files. | P1 |

### 5.4 Time

| ID | Requirement | Priority |
|---|---|---|
| TIM-1 | Focus timer, countdown, stopwatch and alarm. Several can run together. | P0 |
| TIM-2 | Remaining time stays visible in Glance. | P0 |
| TIM-3 | Timers survive sleep and restart. | P0 |
| TIM-4 | Type a timer in plain words, such as `25m tea`. | P1 |
| TIM-5 | Ambient sounds that fade out when the timer ends. | P1 |
| TIM-6 | Starting focus can turn on Do Not Disturb. | P1 |

### 5.5 Agents

| ID | Requirement | Priority |
|---|---|---|
| AGT-1 | Connect through the [Agent Client Protocol](https://agentclientprotocol.com/protocol/overview) (ACP) for sessions started from Kelp, and through each agent's own hooks for sessions already open in a terminal. Off by default. Details in section 8. | P0 |
| AGT-2 | States: Thinking, Working, Waiting, Done, Error, each with a one-line summary and elapsed time. | P0 |
| AGT-3 | One-click setup for Claude Code, Codex, Gemini CLI and OpenCode, showing the exact change before making it. | P0 |
| AGT-4 | **Answer from the island:** pick an option or type a reply where the agent supports it. | P1 |
| AGT-5 | **Jump to the terminal** window that the agent is running in. | P1 |
| AGT-6 | Permission requests show the full command. Never auto-approve, and never approve on a single accidental click. | P1 |
| AGT-7 | Several agents, and helpers grouped under their parent. | P1 |
| AGT-8 | Start a new agent session from the island: pick a folder, type the task. | P1 |

### 5.6 Launcher

| ID | Requirement | Priority |
|---|---|---|
| LCH-1 | Opens with a shortcut. The default must not collide with PowerToys Run or the Windows window menu, so first launch checks and suggests a free one. | P1 |
| LCH-2 | Apps, files, sums, unit conversion, Windows settings, system actions. | P1 |
| LCH-3 | Aliases, pinned results, excluded folders, full keyboard control. | P1 |

### 5.7 Home widgets

| ID | Requirement | Priority |
|---|---|---|
| HOM-1 | Arrangeable widgets: clock, calendar, weather, tasks, note, system, battery, next event. | P1 |
| HOM-2 | Today view combining tasks, next event and the running timer. | P1 |
| HOM-3 | Translation and camera preview. | P2 |

### 5.7a Widgets and the library

| ID | Requirement | Priority |
|---|---|---|
| WID-1 | Every tab can be taken out and put back, by right-click or in Settings. What is in it stays. | P0 |
| WID-2 | A widget is one JSON file that only says what to draw (`widgets/FORMAT.md`). It cannot run code or read files. | P0 |
| WID-3 | Add one from the library, from a file, or by pasting. A bad file says what is wrong with it. | P0 |
| WID-4 | Claude Code writes one from a sentence, on the person's own plan, with a live preview before it is added. | P1 |
| WID-5 | A widget that asks the internet names its addresses before it is added, and asks only while it is open. | P0 |
| WID-6 | The website shows the library with working previews, checks a dropped file, and offers it to the library as a pull request. | P1 |

### 5.8 Pebble, the mascot

| ID | Requirement | Priority |
|---|---|---|
| PBL-1 | Pebble reflects real state: sleeps when idle, wears headphones for music, types when an agent works, raises a paw when something is waiting for you, celebrates when something finishes. | P0 |
| PBL-2 | On by default, with the off switch on the first setup screen. Nothing is communicated by Pebble alone. | P0 |
| PBL-3 | Frames stop when the island is hidden or covered. | P0 |
| PBL-4 | Sprite packs so the community can add characters. | P2 |

### 5.9 Motion

Motion is a feature here, not a finish. The prototypes in `design/prototype/` set the bar.

| ID | Requirement | Priority |
|---|---|---|
| MOT-1 | One spring solver for the whole app, using the four named springs in `design.md`. | P0 |
| MOT-2 | Anything that exists in two sizes travels between them. The record in the pill is the record in the panel. | P0 |
| MOT-3 | The timer's water is simulated: it moves when the panel is touched or the time changes. | P1 |
| MOT-4 | Every animation has a still version that carries the same information. | P0 |
| MOT-5 | No frames are drawn when nothing is moving. | P0 |

### 5.10 What shows first

When activities compete, the higher one takes the pill and the next takes the satellite.

1. Alarm or timer ending
2. Agent waiting for you
3. Incoming call or microphone in use
4. File being dragged
5. Running timer
6. Music
7. Agent working
8. Short notices: track change, battery, device connected (2.5 seconds, then return)
9. Nothing: Rest

## 6. Suggested additions

These are missing from WinFloat's public material. The first five are the ones I recommend committing to.

| # | Addition | Why it matters | Effort | Priority |
|---|---|---|---|---|
| 1 | **Answer agents from the island** | Turns a status light into something that saves a trip. The clearest difference. | High | P1 |
| 2 | **Microphone, camera and screen-share status** with one global mute | People check this many times a day, and Windows spreads it across apps. | Medium | P1 |
| 3 | **Performance panel and public benchmarks** | Shows Kelp's own memory and CPU live. Good for trust, very good for a resume. | Low | P0 |
| 4 | **Plugin API**, sandboxed, with declared permissions | Gives contributors somewhere to start and keeps the core small. | High | P2 |
| 5 | **Accessibility from day one** | Screen reader, high contrast, full keyboard use, reduced motion. Rare in this category. | Medium | P0 |
| 6 | Windows notifications with quick actions | Expected of an island. Needs user permission, and limits differ by app. | Medium | P1 |
| 7 | Device moments: Bluetooth battery, charging, USB safely removed | Small, frequent and pleasant. | Low | P1 |
| 8 | Replacement volume and brightness display | Windows shows its own, so hiding it cleanly needs research first. | Medium | P2 |
| 9 | Copy text from the screen (OCR), and a colour picker | Both feed straight into the Pouch. | Medium | P1 |
| 10 | Download and build progress through a small command line tool: `kelp run -- npm build` | Any terminal command becomes a live activity. | Low | P1 |
| 11 | Scenes: Work, Focus, Play, each with its own widgets and rules | Replaces a dozen separate settings. | Medium | P2 |
| 12 | Send to phone over the local network using a QR code | No account needed. | Medium | P2 |
| 13 | Settings as one readable file, with import and export | Good for dotfiles and bug reports. | Low | P0 |

## 7. Performance budget

Measured on 17 December 2026 on one PC: Ryzen 7 6800H, 16 threads, 1920 × 1080 at 125% and 144 Hz, release build, installed and in normal use with other programs open. CPU is a share of the whole processor, counted in cycles with [`tooling/cpu.py`](../tooling/cpu.py). Task Manager's counter misses Kelp's very short bursts and can read 0.00% while it is drawing. These are single-machine figures, not yet a public benchmark, and nothing measures them automatically yet.

| Measure | Target | Measured |
|---|---|---|
| Memory at Rest | 35 MB private working set or less | **9 to 10 MB**, 45 seconds after a fresh start |
| Memory after heavy use | 80 MB or less | **about 21 MB** after 150 openings of all five tabs, and no longer growing. 31 MB with music, covers and the open panel |
| CPU at Rest | 0.1% or less | **0.04%** |
| CPU, pill with music playing | none set | 0.27% |
| CPU, open panel with music playing | none set | **1.25%** |
| Drawing one frame | under 6.9 ms, the time 144 Hz allows | **0.2 to 2.8 ms** typical at 125%, 3.7 ms for the slowest 1%. At 200%: up to 5.7 ms, and 6.6 ms |
| Start to visible | 400 ms or less | **about 200 ms**, 1.1 s at worst |
| Installer | 15 MB or less | **4.4 MB** |

Frames reaching the screen on time (PresentMon) and click to first frame have not been measured.

**How drawing stays cheap.** Direct2D's usual software target wakes one thread per processor for every frame. Kelp gives it a Direct3D 11 software device that may not start threads, so each frame is drawn on one thread for about half the processor time. Loading Direct3D costs about 0.1 s at start. Steady motion is drawn at 48 to 60 frames a second, in whole steps of the screen's rate, and only openings, transitions and drags run at the full rate. The record is drawn only where it shows beside the sleeve.

**Being gentle with Windows.** Asking Windows' media service too often can jam it for every program: an early build did that on 17 December 2026 when a browser tab with music closed. Kelp now listens to each player once, reads at most four times a second, gives up on any answer after two seconds, and reconnects by itself if the service restarts. Eight players killed one after another, and a browser tab closed while paused, left the service's thread count flat.

Three levels of motion: **Full**, **Light**, **Still**. On battery Kelp uses Light unless told otherwise. Still removes all movement and follows the Windows "Animation effects" setting.

## 8. Technical approach

**Built: Rust on Direct2D, no web view and no interface framework.** The island is drawn on the processor into a layered window, which is why it uses so little memory.

| Option | For | Against |
|---|---|---|
| **Rust + [Rune](https://github.com/anomalyco/rune)** (considered) | Already has most of what the island needs; see below | Very new and still changing |
| **Rust + Direct2D** (used) | Smallest footprint, full control of motion | Layout, text input and accessibility are ours to build. Slowest start. |
| C# + WinUI 3 | Fast to build, accessibility included | Heavier runtime, transparent click-through windows are awkward. Same choice as most competitors. |
| Tauri (Rust + web view) | Fastest UI work | The web view brings its own processes, which makes the memory target unrealistic |

### Rune

Rune was the first choice, after a trial. The trial needed its code downloaded and built on this PC, which was never cleared, so 0.1 uses the fallback instead. The result is well inside the budget, so there is no pressing reason to change. Nothing about Rune itself was tested.

### Agents: ACP and hooks

ACP is the common language between editors and coding agents. The program that speaks it **starts the agent itself**. The core protocol has no way to join a session already running in your terminal, so it covers half of what Kelp needs.

| Session | How Kelp connects | What you can do |
|---|---|---|
| Started from Kelp | ACP. [Gemini CLI and OpenCode](https://agentclientprotocol.com/get-started/agents) support it directly; [Claude](https://github.com/agentclientprotocol/claude-agent-acp) and Codex through adapters. | Everything: task, plan, progress, permission, reply |
| Already open in a terminal | The agent's own hooks. They run `kelp hook`, which passes the question to Kelp and the answer back. Gemini CLI can show progress only. | See the state and answer permission requests |

- ACP version 1 is the base. Version 2 is still a preview.
- Kelp speaks the protocol directly, in about 100 lines of `kelp-core`, without the Rust library.
- Proven: if Kelp is closed, or does not answer within 150 seconds, the agent asks in its terminal as usual.
- Tested: a full permission round trip with the real Claude Code against a pretend model; the opening handshake with the real Gemini CLI and OpenCode; a whole ACP session against a stand-in agent. **Not tested with the real thing:** Codex hooks, and the Claude and Codex ACP adapters.

### Parts

- `kelp-core`: priorities, springs, timers, Pouch, agents, the ACP client. No Windows code, so it is fully testable.
- `kelp-ui`: windows, input, drawing, widgets, screen reader tree
- `kelp`: the app, and the Windows parts: media, sound, clipboard, network
- `kelp-link` and `kelp-cli`: the private pipe, and the `kelp` command that agents' hooks run
- `kelp-setup`: installer and uninstaller in one file

### Main risks

| Risk | Response |
|---|---|
| Our own UI layer takes over the project | Limit it to the components in `design.md`. |
| Anti-cheat software dislikes overlays | Never inject into other processes. Hide fully in full-screen games. |
| Unsigned installer triggers SmartScreen | Publish through winget and the Microsoft Store, and look into free signing for open source. |
| Lyrics licensing | Off by default, user-chosen provider, no lyrics in the repository or marketing. |
| Generated art has unclear licence terms | Check Gemini's terms before release. Keep the art separate from the MIT code licence until that is settled. |
| Agent tools change their settings format | One adapter per agent with a version check, and a manual path that always works. |

## 9. Privacy and security

- No account, telemetry or crash upload.
- Each network feature (lyrics, weather) is listed with what it sends, and has its own switch, off by default. Kelp does not check for updates.
- Clipboard database encrypted with a key held by Windows for the signed-in user.
- Hooks reach Kelp through a named pipe that only this Windows account can open, so nothing listens on the network. Messages have a size limit. Text from agents is treated as untrusted and shown as plain text.

## 10. Accessibility

- Every action works from the keyboard, and `Esc` always steps back.
- Names, roles and states exposed to Narrator and NVDA. New activities are announced politely, once.
- Text contrast of at least 4.5:1, including over album colours.
- Respects the Windows animation setting. High contrast and text size are **not done yet**.
- Colour is never the only signal. Every state also has an icon or word.

## 11. Milestones

Each ends in something that runs.

| Milestone | Contents | Done when |
|---|---|---|
| **M0 Design** (done) | This PRD, `design.md`, mascot, mocks, working prototypes of the island and the landing page | You approve them |
| **M1 Shape** (built) | Window, four sizes, springs, click-through, scaling, benchmark tool | Shape is smooth at 144 Hz and Rest meets its budget |
| **M2 Everyday** (built, not yet used for a full day) | Record player and Ring visualizer, timers, Pouch, Pebble, settings | You can use it for a full day |
| **M3 Agents** (built) | ACP sessions, hooks for open terminals, setup, answering | A Claude Code question is answered from the island |
| **M4 Public** (installer done) | Landing page, installer, docs, accessibility pass, contributor guide | 0.1 released |
| **Demo videos** | Short films of each feature, recorded from the real app | After 0.1, once the app looks like the prototype |
| **M5 1.0** | Launcher, mixer, widgets, notifications, multi-monitor | All P1 items done |

### How we know it worked

Because there is no telemetry, success is measured from outside: CI benchmarks inside budget for every release, installs through winget and GitHub, outside contributors, and issues closed. For the resume: a public benchmark page, a write-up of the motion system, and a 60-second demo.

## 12. Decisions

| # | Question | Answer |
|---|---|---|
| 1 | Name | **Kelp.** A GitHub search found no clashing Windows or island project. Trademarks and domains are not checked. |
| 2 | Language | **Rust**, on Direct2D. Rune was not tried. |
| 3 | Licence | **MIT** for the code |
| 4 | Mascot | **On by default**, off switch on the first setup screen |
| 5 | Agents | **ACP**, plus hooks for terminals that are already open |
| 6 | Demo videos | **Later**, after 0.1 |
| 7 | What ships first | Everything listed as built in section 5, including answering agents |
