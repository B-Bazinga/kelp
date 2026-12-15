import pathlib
HEAD = '''<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>%s</title>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=National+Park:wght@600;700;800&family=Hanken+Grotesk:wght@400;500;600;700&family=Martian+Mono:wght@400;500;600&display=swap">
<style>*{margin:0;box-sizing:border-box}body{font-family:var(--font-text);color:var(--color-ink);-webkit-font-smoothing:antialiased}h1,h2,h3{font-family:var(--font-sign);font-weight:800;letter-spacing:-.02em}img{display:block}
.px{image-rendering:pixelated;background-repeat:no-repeat}%s</style></head>'''

def screen(panel, title, text, pos, extra=""):
    return f'''<article class="scr"><div class="wall px" style="background-position:{pos}"><doop-use component="{panel}"></doop-use>{extra}</div><h2>{title}</h2><p>{text}</p></article>'''

OPEN = HEAD % ("Kelp: the open island", '''
body{background:var(--color-fog);width:1600px;height:1360px;padding:56px 64px}
.g{display:grid;grid-template-columns:1fr 1fr;gap:44px 40px}.scr>h2{font-size:28px;line-height:1.1;margin-top:18px}.scr>p{font-size:16px;color:var(--color-moss);margin-top:5px}
.wall{position:relative;height:470px;border-radius:8px;overflow:hidden;background-image:url({{a:cove}});background-size:1440px auto;display:flex;justify-content:center;align-items:flex-start}
h1{font-size:60px;line-height:1;margin-bottom:34px}.peb{position:absolute;bottom:22px;right:44px}''') + '''<body><h1>Open</h1><main class="g">''' + \
  screen("PanelNow", "Now", "The song is a record. Scratch it, seek, skip, read along.", "-340px -60px") + \
  screen("PanelPouch", "Pouch", "Files and copies in one place. Drag anything out, or click to copy it again.", "0 -340px") + \
  screen("PanelTime", "Time", "The panel drains as the timer runs. The gold line is the water surface.", "-340px -340px") + \
  screen("PanelAgents", "Agents", "A waiting agent shows its question, the exact command and the choices.", "-680px -60px") + '''</main></body></html>'''

FRAMES = {"03-island-open": (OPEN, 1600, 1360)}
def write(fill):
    from frames2 import STATES, PEBBLE, LANDING
    FRAMES.update({"01-landing": (LANDING, 1440, 6461), "02-island-states": (STATES, 1600, 1080), "04-pebble": (PEBBLE, 1600, 1180)})
    from frames3 import MUSIC, SETUP, ART
    FRAMES.update({"05-music-and-home": (MUSIC, 1600, 1360), "06-first-launch-and-settings": (SETUP, 1600, 1590), "07-art-board": (ART, 1600, 1710)})
    p = pathlib.Path("designs"); p.mkdir(exist_ok=True)
    for n, (h, w, hh) in FRAMES.items(): (p / f"{n}.html").write_text(fill(h), encoding="utf8"); print(n, w, hh)
