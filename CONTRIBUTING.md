# Contributing to Kelp

Thank you for being here. Small fixes can go straight to a pull request. For something larger, open an issue first, so nobody builds a thing twice.

## Ways to help

| | Needs |
|---|---|
| **Make a widget** | A text editor. See below |
| **Report a problem** | Your Windows version, screen scaling, and what you did |
| **Try an agent** | Codex, or Claude Code and Codex sessions started from Kelp, need people who use them daily |
| **Improve the website or the guide** | Node 24 |
| **Work on the app** | Windows, Rust |

## Make a widget

1. Read [widgets/FORMAT.md](widgets/FORMAT.md) and copy a widget that is close to yours.
2. Drop the file on the **Widgets** section of the website. It shows the widget working, or says what is wrong with it.
3. Press **Send it to the library**, or put the file in `widgets/` and open a pull request. The file name is its `id`.

GitHub checks the file. Once it is merged it joins the library by itself, so leave `widgets/index.json` alone.

## Build

You need [Rust](https://rustup.rs) with the MSVC tools, and Git Bash.

```sh
cargo test --workspace      # tests
cargo run -p kelp           # the app. Quit an installed Kelp first
bash tooling/build.sh       # dist/KelpSetup.exe
bash tooling/shots.sh out   # a picture of every view, with made-up data
```

The website:

```sh
cd site
npm ci
npm run dev                 # work on it
npm run check               # types
npm run build               # plain files in site/dist
node check-widgets.mjs      # does the page read every widget the way the app does?
```

Addresses, such as the download link, are all in `site/src/config.ts`.

## Where things are

| Folder | What is in it |
|---|---|
| `crates/kelp-core` | Rules and data. No Windows code, so it is easy to test |
| `crates/kelp-ui` | Windows, drawing, controls, screen reader support |
| `crates/kelp` | The app |
| `crates/kelp-link`, `crates/kelp-cli` | The private pipe, and the `kelp` command |
| `crates/kelp-setup` | Installer and uninstaller |
| `site` | The website and the guide |
| `widgets` | The widget library and its format |
| `assets` | Art, fonts and the icon. See [assets/README.md](assets/README.md) |
| `tooling` | Scripts that build, test and prepare art |

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how they work together.

## Test the app by machine

These run Kelp on a hidden desktop with its own settings folder, so your screen and your own Kelp stay as they are. They need Python with Pillow.

| Script | What it tries |
|---|---|
| `tooling/press_all.py` | Every control on every settings page |
| `tooling/carry.py` | Dragging the island, the Pouch, camera, notifications, screenshots |
| `tooling/tabs.py` | Dragging tabs into a new order |
| `tooling/parts.py` | Widgets, own scenes, plan meters |
| `tooling/cpu.py` | Processor use, counted in cycles |

## Before you open a pull request

- `cargo test --workspace` passes, and so does `npm run check` if you touched the site.
- It stays light: nothing is drawn when nothing moves. If you changed drawing or timing, say what `tooling/cpu.py` shows before and after.
- It works from the keyboard, and with motion set to **Still**.
- Anything new that goes online is off until somebody turns it on, and the README says what it sends.
- Kelp never approves an agent's question by itself.
- Words are plain and short. [docs/DESIGN.md](docs/DESIGN.md) has the voice, the colours and the motion.

By contributing you agree that your work is shared under the [MIT licence](LICENSE), and that you follow the [code of conduct](CODE_OF_CONDUCT.md).

## Making a release

Maintainers: raise the version in `Cargo.toml`, add it to `CHANGELOG.md`, run `bash tooling/build.sh`, try the installer, then

```sh
gh release create v0.2.0 dist/KelpSetup.exe --title "Kelp 0.2.0" --notes-file notes.md
```

Keep the name `KelpSetup.exe`. The download button on the website always takes that file from the newest release.
