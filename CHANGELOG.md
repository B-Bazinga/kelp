# Changelog

## 0.2.0 (18 December 2026)

**New**

- **Clear the Pouch by section.** Files, text, code, colours, everything, or only what a search found. Pinned things stay, and Undo brings the rest back for 12 seconds.
- **Music plays on when you close the player.** The X of a playing window now only hides it. Control it from the island, bring the window back, or close it for good there. Pause first, or press Alt+F4, to close it as before. Settings, Music has a switch.
- **A lyrics button** in the player.

**Fixed**

- The pin and the bin in the Pouch did nothing, because the tile under them took the press.
- Lyrics were often missing: Kelp asked before it knew how long the song was, then remembered the empty answer for good. It now waits, understands titles like "Artist - Song (Official Video)", and asks again later.
- After moving through a song, the bar and the lyrics jumped back for a few seconds. Very quick taps on the bar were lost.
- Copying a large, detailed picture could freeze the island and the clipboard for two seconds, and large pictures made the Pouch stutter as it opened. Both now happen in the background.
- Pebble's raft covered the plus in the tab row while a timer ran.

## 0.1.0 (17 December 2026)

The first public version.

- **The island:** four sizes that flow into each other, dragged anywhere, hidden in full-screen apps.
- **Music:** any player that Windows knows, a record you can scratch, three visualizers, four scenes or your own pictures, lyrics, and a volume for every app.
- **Pouch:** files and clipboard history in one place, encrypted for your account.
- **Time:** focus rounds, countdowns, stopwatches and alarms, typed in plain words.
- **Camera:** screenshots and photos.
- **Agents:** Claude Code, Codex, Gemini CLI and OpenCode. Answer their questions, start sessions, and see what is left of your plan.
- **Widgets:** a library of fourteen, your own from a file, or one that Claude Code writes from a sentence.
- **Pebble**, who can be switched off.

Not there yet: a signed installer, high contrast mode, right-to-left text, Mac and Linux.
