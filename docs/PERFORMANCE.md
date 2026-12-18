# Performance

Measured on 17 December 2026 on one PC: Ryzen 7 6800H, 16 threads, 1920 × 1080 at 125% and 144 Hz, release build, installed and in normal use with other programs open. CPU is a share of the whole processor, counted in cycles with [`tooling/cpu.py`](../tooling/cpu.py). Task Manager's counter misses Kelp's very short bursts and can read 0.00% while it is drawing. These are single-machine figures, not yet a public benchmark, and nothing measures them automatically yet.

| Measure | Target | Measured |
|---|---|---|
| Memory at Rest | 35 MB private working set or less | **about 11 MB**, 45 seconds after a fresh start |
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

**Pictures stay off the window's thread.** Copied pictures are unpacked and saved on the side, and so are the small views in the Pouch. Opening a Pouch with six 4K pictures takes the window's thread about 190 ms of work, spread over the whole movement, where it once took 500 ms. Copying a detailed 4K picture holds the window up for 9 ms, where it once took 2.3 seconds.

**The watcher for closed players** adds about 0.04 ms to a mouse event, and only runs while a playing window can be seen.

Three levels of motion: **Full**, **Light**, **Still**. On battery Kelp uses Light unless told otherwise. Still removes all movement and follows the Windows "Animation effects" setting.
