# How Kelp is put together

```mermaid
flowchart LR
  win[Windows: media, sound,<br>clipboard, camera] --> bus
  term[Agent in your terminal] --> cli[kelp hook] -->|named pipe| bus
  acp[Agent started from Kelp] <-->|ACP| bus
  bus[bus.rs<br>one queue] --> app[app.rs<br>what Kelp knows]
  app --> island[island.rs, panels.rs<br>what it shows]
  island --> ui[kelp-ui<br>draws it]
```

Everything that can wait runs on its own thread and sends what it found through `bus.rs`. One thread owns the state and draws. So the island never hangs on a slow player, and there are no locks around the interface.

## The crates

| Crate | Job |
|---|---|
| `kelp-core` | Springs, timers, the Pouch, agents, widgets, settings, and the rules for what shows first. Pure Rust, no Windows |
| `kelp-ui` | A small interface kit: a Direct2D painter, pixel sprites, controls, windows, and a tree for screen readers |
| `kelp` | The app, and every conversation with Windows |
| `kelp-link` | The named pipe. Only your Windows account can open it |
| `kelp-cli` | The `kelp` command, which agents' hooks run |
| `kelp-setup` | Installer and uninstaller, with everything it installs packed at its end |

## Drawing

Controls are immediate-mode: each one draws itself, reports what happened, and leaves a note for screen readers. Direct2D draws on the processor into a bitmap, which goes to a layered window. An idle island therefore needs no graphics memory.

**A frame is drawn only when something moved, was touched, or asked to be woken.** That is why Kelp rests at 0.04% of the processor. Keep it that way.

Everything that moves uses one spring solver with four named springs. A spring can be turned round half way and keeps its speed, so no movement ever has to finish first.

## What shows first

When several things happen at once, the higher one takes the pill and the next waits beside it. `kelp-core/src/activity.rs` decides:

1. An alarm or timer ending
2. An agent waiting for you
3. A file being dragged
4. Short notices, such as a saved screenshot
5. A running timer
6. Music
7. An agent working
8. Nothing: the time, and Pebble asleep

## Playing on without a window

No program is changed and nothing is put into one. `kelp/src/keep.rs` listens for mouse presses, only while a playing window can be seen, asks that window whether its close button is under the pointer, and if so hides the window instead. Mouse moves pass straight through. The list of hidden windows is also in a file, so they come back after a crash. They come back too when Kelp quits, and when a player has had nothing to play for a few seconds.

## Agents

There are two ways in, because the [Agent Client Protocol](https://agentclientprotocol.com) cannot join a session that is already running.

| Session | How |
|---|---|
| Started from Kelp | ACP, version 1. Gemini CLI and OpenCode speak it; Claude and Codex through adapters |
| Already open in a terminal | The agent's own hooks run `kelp hook`, which passes the question to Kelp and the answer back |

If Kelp is closed, or does not answer within 150 seconds, the agent asks in its terminal as usual. The first click after the panel opens is ignored for 400 ms, so nothing is approved by accident, and Enter never approves.

## Widgets

A widget is data: values to keep, sums to work out, and things to draw. `kelp-core/src/widget.rs` reads it in the app, `site/src/widget.ts` on the website. Both must agree, and `site/check-widgets.mjs` compares them.

The library is the `widgets` folder. After a merge, GitHub rebuilds `widgets/index.json`, which the website reads live and the app reads when somebody presses **Look for new ones**.

## The website

React, built to plain files. `prerender.mjs` writes the finished markup into each page, so it can be read before any script has run. One loop in `engine.ts` drives everything that moves, and skips what is off the screen.

## Being gentle with Windows

Asking Windows' media service too often can jam it for every program. Kelp listens to each player once, reads at most four times a second, gives up on any answer after two seconds, and reconnects if the service restarts.
