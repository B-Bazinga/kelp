"""Builds the Doop components and frames for Kelp. Run from design/doop:  python build.py
Writes components.json (for `doop call create_components`) and designs/*.html (for `doop push`)."""
import json, pathlib, re, urllib.request
HOST = "http://localhost:4400"
ASSET = {}
for line in open("assets.txt"):
    url, path = line.split(); ASSET[pathlib.Path(path).stem] = url
ASSET.update(cover=f"{HOST}/a/UapBcdDlxA.png")
ATLAS = json.load(open("../../assets/mascot/atlas.json"))
PROPS = json.load(open("../../assets/props/atlas.json"))
import vinyl
CACHE = pathlib.Path(".icons"); CACHE.mkdir(exist_ok=True)

def icon(name, size=16):
    f = CACHE / (name.replace(":", "_") + ".svg")
    if not f.exists():
        s, n = name.split(":"); f.write_bytes(urllib.request.urlopen(f"{HOST}/icons/iconify/{s}/{n}.svg").read())
    svg = re.sub(r'\s(width|height)="[^"]*"', "", f.read_text(), count=2)
    return svg.replace("<svg", f'<svg aria-hidden="true" width="{size}" height="{size}" style="flex:none;display:block"', 1)

def fill(t):
    t = re.sub(r"\{\{i:([\w:-]+?)(?:@(\d+))?\}\}", lambda m: icon(m[1], int(m[2] or 16)), t)
    return re.sub(r"\{\{a:(\w+)\}\}", lambda m: ASSET[m[1]], t)

# ---------------------------------------------------------------- components
pebble_css = """.pb{--s:2;display:block;width:calc(var(--w)*var(--s)*1px);height:calc(var(--h)*var(--s)*1px);background-repeat:no-repeat;background-size:calc(var(--w)*var(--s)*4px) auto;image-rendering:pixelated;animation:pb var(--d) steps(4) infinite}
@keyframes pb{to{background-position-x:calc(var(--w)*var(--s)*-4px)}}
@media (prefers-reduced-motion:reduce){.pb{animation:none}}
""" + "".join(f'.pb[data-scale="{n}"]{{--s:{n}}}' for n in "1234568") + "".join(
    f'\n.pb[data-state="{k}"]{{--w:{v["width"]};--h:{v["height"]};--d:{4/v["fps"]:.2f}s;background-image:url({ASSET[k]})}}' for k, v in ATLAS.items())

ISL = """.isl{position:relative;width:680px;height:236px;background:var(--color-slate);color:var(--color-foam);border-radius:0 0 var(--radius-island) var(--radius-island);padding:0 20px 20px;font-family:var(--font-text);font-size:var(--text-ui);line-height:1.35;text-align:left}
.isl:before,.isl:after{content:"";position:absolute;top:0;width:14px;height:14px}
.isl:before{left:-14px;background:radial-gradient(circle at 0 100%,transparent 13.5px,var(--color-slate) 14px)}
.isl:after{right:-14px;background:radial-gradient(circle at 100% 100%,transparent 13.5px,var(--color-slate) 14px)}
.isl .sub{color:var(--color-mist);font-size:var(--text-ui-small)}
.isl .body{display:grid;gap:16px;height:172px;margin-top:4px}
"""
C = []
def comp(name, desc, html, css, w, h, props=None, auto=False):
    C.append(dict(name=name, description=desc, html=fill(html), css=fill(css), width=w, height=h, auto_props=auto, props=props or []))

comp("Button", "Every action. primary is the single orange action in a view, quiet sits beside it, island and island-go live inside the island.",
 '<a class="btn" href="#" data-tone="primary"><span data-doop-prop="label">Download for Windows</span></a>',
 """.btn{display:inline-flex;align-items:center;justify-content:center;height:56px;padding:0 28px;border-radius:16px;font:700 18px/1 var(--font-text);text-decoration:none;white-space:nowrap;transition:transform .15s,background .15s}
.btn:hover{transform:translateY(-2px)}.btn:active{transform:translateY(1px) scale(.985)}
.btn:focus-visible{outline:2px solid var(--color-gold);outline-offset:2px}
.btn[data-tone="primary"]{background:var(--color-garibaldi);color:var(--color-ink)}
.btn[data-tone="quiet"]{background:transparent;color:var(--color-foam);box-shadow:inset 0 0 0 2px var(--color-foam)}
.btn[data-tone="ink"]{background:var(--color-ink);color:var(--color-foam)}
.btn[data-tone="island"]{height:34px;padding:0 14px;border-radius:11px;font-size:13px;font-weight:600;background:var(--color-slate-3);color:var(--color-foam)}
.btn[data-tone="island-go"]{height:34px;padding:0 14px;border-radius:11px;font-size:13px;background:var(--color-garibaldi);color:var(--color-ink)}""",
 300, 100, [dict(name="label", type="text"), dict(name="tone", type="enum", options=["primary", "quiet", "ink", "island", "island-go"])])

comp("Pebble", "The otter. state follows what the app is doing. scale is a whole number so the pixels stay square.",
 '<span class="pb" role="img" aria-label="Pebble the otter" data-state="idle" data-scale="4"></span>', pebble_css, 400, 300,
 [dict(name="state", type="enum", options=list(ATLAS)), dict(name="scale", type="enum", options=list("1234568"))])

tab = lambda n, i: f'<span class="t" data-t="{n}">{{{{i:{i}@17}}}}</span>'
comp("IslandBar", "Top row of the open island: five tabs and device status.",
 '<div class="bar" data-active="now">' + tab("now", "ph:music-notes-fill") + tab("pouch", "ph:tote-fill") + tab("time", "ph:timer-fill") + tab("agents", "ph:robot-fill") + tab("home", "ph:squares-four-fill") +
 '<span class="sp"></span>{{i:ph:microphone-slash-fill@16}}<span class="pw">82%</span>{{i:ph:gear-six-fill@16}}</div>',
 """.bar{display:flex;align-items:center;gap:4px;height:44px;color:var(--color-mist)}.bar .sp{flex:1}.bar .pw{font:500 11px/1 var(--font-time);margin:0 8px 0 10px}
.bar .t{display:grid;place-items:center;width:36px;height:30px;border-radius:11px}
""" + "".join(f'.bar[data-active="{n}"] .t[data-t="{n}"]{{background:var(--color-slate-3);color:var(--color-foam)}}' for n in ("now", "pouch", "time", "agents", "home")),
 640, 60, [dict(name="active", type="enum", options=["now", "pouch", "time", "agents", "home"])])

comp("Vinyl", "The playing song as a record. size large sits in the open island, small in pickers. viz ring shows the sound around it.",
 '<div class="vin" data-size="large" data-viz="ring">' + vinyl.ring() + vinyl.record() + '<span class="lab"><img src="{{a:cover}}" alt=""></span>' + vinyl.ARM + vinyl.tide().replace("v-tide", "v-tide sm") + vinyl.kelp(680, 236, 18, None, 150).replace("v-kelp", "v-kelp sm") + '</div>',
 """.vin{position:relative;width:200px;height:200px}.vin svg{position:absolute;inset:0;width:100%;height:100%;overflow:visible}.vin .lab{position:absolute;left:36.75%;top:36.75%;width:26.5%;height:26.5%;border-radius:50%;overflow:hidden;box-shadow:0 0 0 1.5px var(--color-slate);animation:spin 1.8s linear infinite}
.vin .lab img{display:block;width:100%;height:100%;object-fit:cover}.vin .lab:after{content:"";position:absolute;left:50%;top:50%;width:6px;height:6px;margin:-3px;border-radius:3px;background:var(--color-slate)}@keyframes spin{to{transform:rotate(1turn)}}@media (prefers-reduced-motion:reduce){.vin .lab{animation:none}}
.vin[data-size="small"]{width:140px;height:140px}.vin .vz{display:none}.vin[data-viz="ring"] .v-ring{display:block}.vin[data-size="small"][data-viz="tide"] .v-tide,.vin[data-size="small"][data-viz="kelp"] .v-kelp{display:block;inset:auto;left:-100px;bottom:-4px;width:340px;height:118px}""",
 240, 220, [dict(name="size", type="enum", options=["large", "small"]), dict(name="viz", type="enum", options=["ring", "tide", "kelp"])])

comp("PanelNow", "Open island, Now tab: the record player, lyrics and Pebble. viz picks the visualizer.",
 '<section class="isl nw" data-viz="ring">' + vinyl.tide() + vinyl.kelp() + """<doop-use component="IslandBar" active="now"></doop-use>
<div class="disc"><doop-use component="Vinyl" size="large" viz="tide"></doop-use>""" + vinyl.ring() + """</div>
<div class="mid"><div><b class="ti">Low Tide</b><div class="sub">Marrow Bay</div></div><div><div class="trk"><i></i></div><div class="tm"><span>1:42</span><span>3:58</span></div></div>
<div class="ctl">{{i:ph:waves-bold@18}}{{i:ph:skip-back-fill@21}}<span class="pl">{{i:ph:pause-fill@22}}</span>{{i:ph:skip-forward-fill@21}}{{i:ph:speaker-high-fill@18}}</div></div>
<div class="lyr"><p>Let the slow water hold you</p><p class="on">Morning will find us</p></div><span class="oy"><doop-use component="Pebble" state="dance" scale="2"></doop-use></span></section>""",
 ISL + """.nw{overflow:visible}.nw>*{position:absolute}.nw>.vz{left:0;top:0;width:680px;height:236px;display:none;border-radius:0 0 var(--radius-island) var(--radius-island)}.nw[data-viz="tide"]>.v-tide,.nw[data-viz="kelp"]>.v-kelp,.nw[data-viz="ring"] .v-ring{display:block}.nw>doop-use:first-of-type,.nw>.bar{left:20px;right:20px;top:0}
.nw .disc{left:18px;top:36px;width:200px;height:200px}.nw .disc>.v-ring{position:absolute;inset:0;display:none}.nw[data-viz="ring"] .disc>.v-ring{display:block}
.nw .mid{left:236px;top:54px;width:248px;height:162px;display:flex;flex-direction:column;justify-content:space-between}.nw .ti{font:700 24px/1.1 var(--font-sign);letter-spacing:-.01em}
.nw .trk{height:6px;border-radius:3px;background:var(--color-slate-3)}.nw .trk i{display:block;width:43%;height:6px;border-radius:3px;background:var(--color-gold)}.nw .tm{display:flex;justify-content:space-between;margin-top:7px;font:500 10.5px/1 var(--font-time);color:var(--color-foam)}
.nw .ctl{display:flex;align-items:center;justify-content:space-between;padding:0 10px}.nw .pl{display:grid;place-items:center;width:44px;height:44px;border-radius:15px;background:var(--color-foam);color:var(--color-slate)}
.nw .lyr{left:504px;top:58px;width:156px;font-weight:600;color:var(--color-mist)}.nw .lyr p{margin:0 0 8px}.nw .lyr .on{color:var(--color-foam)}.nw .oy{right:24px;bottom:4px}""", 720, 260,
 [dict(name="viz", type="enum", options=["ring", "tide", "kelp"])])

comp("Creature", "Sea life for the website. scale is a whole number.",
 '<span class="cr" role="img" aria-label="" data-kind="turtle" data-scale="3"></span>',
 """.cr{--s:3;display:block;width:calc(var(--w)*var(--s)*1px);height:calc(var(--h)*var(--s)*1px);background-size:calc(var(--w)*var(--s)*4px) auto;image-rendering:pixelated;animation:cr var(--d) steps(4) infinite}@keyframes cr{to{background-position-x:calc(var(--w)*var(--s)*-4px)}}@media (prefers-reduced-motion:reduce){.cr{animation:none}}
""" + "".join(f'.cr[data-scale="{n}"]{{--s:{n}}}' for n in "12345") + "".join(f'.cr[data-kind="{k}"]{{--w:{v["width"]};--h:{v["height"]};--d:{4/v["fps"]:.2f}s;background-image:url({ASSET[k]})}}' for k, v in PROPS.items()), 260, 220,
 [dict(name="kind", type="enum", options=list(PROPS)), dict(name="scale", type="enum", options=list("12345"))])

comp("Switch", "On and off. Used on light surfaces, always beside its label.", '<span class="sw" role="switch" aria-checked="true" data-state="on"><i></i></span>',
 """.sw{display:block;flex:none;width:58px;height:34px;border-radius:17px;background:var(--color-moss);padding:4px}.sw i{display:block;width:26px;height:26px;border-radius:13px;background:var(--color-foam);transition:transform .25s}.sw[data-state="on"]{background:var(--color-ink)}.sw[data-state="on"] i{background:var(--color-gold);transform:translateX(24px)}""", 100, 60,
 [dict(name="state", type="enum", options=["on", "off"])])

comp("PanelHome", "Open island, Home tab: time and next event, weather, three things to do.",
 """<section class="isl"><doop-use component="IslandBar" active="home"></doop-use><div class="body hom"><div class="ck"><b>9:41</b><span>Tuesday 15 December</span><p><i></i><span><strong>Call with Mara</strong>10:30, in 49 minutes</span></p></div><div class="we"><b>11°</b><span>Fog, clear by noon</span></div>
<div class="td"><div><i></i><span>Send the lease back</span></div><div class="ok"><i>{{i:ph:check-bold@13}}</i><span>Water the plants</span></div><div><i></i><span>Review Codex tests</span></div></div></div></section>""",
 ISL + """.hom{grid-template-columns:196px 196px 1fr;gap:12px!important}.hom>div{position:relative;height:168px;border-radius:16px;background:var(--color-slate-2);padding:14px 16px;overflow:hidden}.hom .ck b{font:600 46px/1 var(--font-time);letter-spacing:-.06em;display:block;margin-bottom:8px}.hom .ck span{color:var(--color-mist)}
.hom .ck p{position:absolute;left:16px;bottom:14px;margin:0;display:flex;gap:10px;font-size:12px}.hom .ck p i{width:3px;border-radius:2px;background:var(--color-gold)}.hom .ck strong{display:block;color:var(--color-foam);font-size:13px}.hom .we{background:#d9e4dc url({{a:cover}}) center 70%/cover;image-rendering:pixelated;color:var(--color-ink)}.hom .we b{font:800 38px/1 var(--font-sign);display:block}.hom .we span{font-weight:600}
.hom .td{display:flex;flex-direction:column;justify-content:space-around;padding:8px 18px;font-weight:600}.hom .td div{display:flex;gap:10px;align-items:center}.hom .td i{width:20px;height:20px;border-radius:7px;box-shadow:inset 0 0 0 2px var(--color-mist);flex:none;display:grid;place-items:center;color:var(--color-ink)}.hom .td .ok i{background:var(--color-mint);box-shadow:none}.hom .td .ok span{color:var(--color-mist);text-decoration:line-through}""", 720, 260)

comp("FileTile", "One thing in the Pouch.",
 '<div class="ft" data-kind="image"><div class="pv"><img src="{{a:cover}}" alt="" class="k-image"><span class="k-file">{{i:ph:file-pdf-fill@34}}</span><span class="k-code">{{i:ph:code-bold@30}}</span><span class="k-colour"></span><span class="k-link">{{i:ph:link-bold@30}}</span></div><b data-doop-prop="name">cove.png</b><span class="sub" data-doop-prop="meta">Image, 54 KB</span></div>',
 """.ft{width:118px;font:600 var(--text-ui)/1.3 var(--font-text);color:var(--color-foam)}.ft .pv{height:84px;border-radius:var(--radius-tile);background:var(--color-slate-2);display:grid;place-items:center;overflow:hidden;margin-bottom:8px;color:var(--color-gold)}
.ft .pv>*{display:none}.ft .pv img{width:100%;height:100%;object-fit:cover;image-rendering:pixelated}.ft .k-colour{width:100%;height:100%;background:var(--color-garibaldi)}
.ft b{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-weight:600}.ft .sub{font-weight:400;font-size:var(--text-ui-small);color:var(--color-mist);white-space:nowrap}
""" + "".join(f'.ft[data-kind="{k}"] .k-{k}{{display:grid;place-items:center}}' for k in ("image", "file", "code", "colour", "link")), 140, 150,
 [dict(name="kind", type="enum", options=["image", "file", "code", "colour", "link"]), dict(name="name", type="text"), dict(name="meta", type="text")])

comp("PanelPouch", "Open island, Pouch tab: files and copies together.",
 """<section class="isl"><doop-use component="IslandBar" active="pouch"></doop-use><div class="body pch"><div class="flt"><span class="on">All</span><span>Files</span><span>Text</span><span>Code</span><span>Colours</span><span class="sp"></span><span class="se">{{i:ph:magnifying-glass-bold@14}} Search</span></div>
<div class="row"><doop-use component="FileTile" kind="file" name="lease-2027.pdf" meta="PDF, 1.2 MB"></doop-use><doop-use component="FileTile" kind="image" name="cove.png" meta="Image, 54 KB"></doop-use><doop-use component="FileTile" kind="colour" name="#FF5A1F" meta="Colour"></doop-use><doop-use component="FileTile" kind="code" name="cargo build -r" meta="Code"></doop-use><doop-use component="FileTile" kind="link" name="montereybay..." meta="Link"></doop-use></div></div></section>""",
 ISL + """.pch{grid-template-rows:30px 1fr;gap:12px!important}.pch{gap:12px}.pch .flt{display:flex;align-items:center;gap:4px;font-weight:600;color:var(--color-mist)}.pch .flt span{padding:6px 11px;border-radius:10px;line-height:1.2}.pch .flt .on{background:var(--color-foam);color:var(--color-slate)}.pch .flt .sp{flex:1}.pch .flt .se{display:flex;gap:6px;align-items:center;background:var(--color-slate-2)}
.pch .row{display:flex;justify-content:space-between}""".replace(".pch{grid-template-rows:30px 1fr;gap:12px!important}", ".pch{grid-template-rows:30px 1fr}"), 720, 260)

comp("PanelTime", "Open island, Time tab: the panel drains as the timer runs.",
 """<section class="isl tmr"><div class="lvl"></div><div class="in"><doop-use component="IslandBar" active="time"></doop-use><div class="body"><div><div class="sub">Focus, round 2 of 4</div><div class="big">18:24</div></div>
<div class="rt"><div class="pre"><span>5</span><span class="on">25</span><span>50</span></div><div class="ac"><doop-use component="Button" tone="island" label="Pause"></doop-use><doop-use component="Button" tone="island" label="Add 5 min"></doop-use></div><div class="oth">{{i:ph:coffee-fill@15}}<span>Tea</span><b>2:10</b></div></div></div></div>
<span class="pos"><doop-use component="Pebble" state="float" scale="1"></doop-use></span></section>""",
 ISL + """.tmr{overflow:visible}.tmr .lvl{position:absolute;left:0;right:0;bottom:0;height:104px;background:var(--color-forest-2);border-top:3px solid var(--color-gold);border-radius:0 0 var(--radius-island) var(--radius-island)}.tmr .in{position:relative}
.tmr .body{grid-template-columns:1fr 232px}.tmr .big{font:600 76px/1 var(--font-time);letter-spacing:-.06em;margin-top:22px}.tmr .rt{display:flex;flex-direction:column;gap:12px;justify-content:space-between;height:160px}
.tmr .pre{display:flex;gap:6px}.tmr .pre span{flex:1;text-align:center;padding:9px 0;border-radius:11px;background:var(--color-slate-3);font:500 13px/1 var(--font-time)}.tmr .pre .on{background:var(--color-gold);color:var(--color-ink)}
.tmr .ac{display:flex;gap:6px}.tmr .ac>*{flex:1}.tmr .oth{display:flex;align-items:center;gap:8px;font-weight:600}.tmr .oth b{margin-left:auto;font:500 13px/1 var(--font-time)}
.tmr .pos{position:absolute;left:284px;bottom:84px}""", 720, 260)

comp("PanelAgents", "Open island, Agents tab: an agent waiting for an answer.",
 """<section class="isl"><doop-use component="IslandBar" active="agents"></doop-use><div class="body agt"><div class="q"><div class="hd"><span class="lg">{{i:simple-icons:claude@18}}</span><b>Claude Code</b><span class="sub">kelp-shell</span><span class="dot"></span><span class="need">Needs an answer</span></div>
<p>Run the database migration on the staging copy?</p><code>sqlx migrate run --source db/staging</code>
<div class="ac"><doop-use component="Button" tone="island-go" label="Allow once"></doop-use><doop-use component="Button" tone="island" label="Deny"></doop-use><doop-use component="Button" tone="island" label="Reply"></doop-use><doop-use component="Button" tone="island" label="Go to terminal"></doop-use></div></div>
<div class="ls"><div><span class="lg">{{i:simple-icons:openai@16}}</span><p><b>Codex</b><span class="sub">Writing tests, 4 min</span></p></div><div><span class="lg">{{i:simple-icons:googlegemini@16}}</span><p><b>Gemini CLI</b><span class="sub ok">Done, 12 files changed</span></p></div></div></div></section>""",
 ISL + """.agt{grid-template-columns:1fr 196px}.agt .lg{display:grid;place-items:center;width:30px;height:30px;border-radius:10px;background:var(--color-slate-3);flex:none}
.agt .q{display:flex;flex-direction:column;justify-content:space-between;height:162px}.agt .hd{display:flex;align-items:center;gap:8px}.agt .hd .dot{width:8px;height:8px;border-radius:4px;background:var(--color-garibaldi);margin-left:auto}.agt .need{font-weight:600}
.agt .q p{font:600 17px/1.25 var(--font-text);margin:0}.agt code{font:500 11.5px/1 var(--font-time);background:var(--color-slate-2);padding:10px 12px;border-radius:10px;color:var(--color-gold)}.agt .ac{display:flex;gap:6px}
.agt .ls{display:flex;flex-direction:column;gap:8px}.agt .ls>div{flex:1;display:flex;align-items:center;gap:10px;background:var(--color-slate-2);border-radius:var(--radius-tile);padding:0 12px;max-height:77px}.agt .ls p{margin:0}.agt .ls b,.agt .ls .sub{display:block}.agt .ls .ok{color:var(--color-mint)}""", 720, 260)

G = {
 "rest": '<span class="zz"><doop-use component="Pebble" state="sleep" scale="1"></doop-use></span><span class="v">9:41</span>',
 "music": '<img src="{{a:cover}}" alt=""><b>Low Tide</b><span class="bars"><i></i><i></i><i></i><i></i></span>',
 "timer": '<span class="hd"><doop-use component="Pebble" state="idle" scale="1"></doop-use></span><b>Focus</b><span class="v">18:24</span><u></u>',
 "waiting": '<span class="hd"><doop-use component="Pebble" state="waiting" scale="1"></doop-use></span><b>Claude needs an answer</b><em></em>',
 "working": '<span class="hd"><doop-use component="Pebble" state="working" scale="1"></doop-use></span><b>Codex</b><span class="m">Writing tests</span><span class="v">4:07</span>',
 "drop": '{{i:ph:tray-arrow-down-fill@18}}<b>Drop it here</b><span class="m">lease-2027.pdf</span>',
 "mic": '<s>{{i:ph:microphone-fill@15}}</s><b>Microphone on</b><span class="m">Discord</span>',
 "done": '<span class="hd"><doop-use component="Pebble" state="celebrate" scale="1"></doop-use></span><b>Tea is ready</b><span class="ok">{{i:ph:check-bold@16}}</span>',
 "battery": '{{i:ph:headphones-fill@18}}<b>Headphones</b><span class="v">74%</span>',
 "dot": '<span class="ring"></span>',
 "clock": '{{i:ph:moon-fill@15}}<span class="v">9:41</span>',
}
comp("Glance", "The closed island. rest is the idle pill, dot is the round satellite in Split, the rest are single activities.",
 '<div class="gl" data-kind="music">' + "".join(f'<div class="k k-{k}">{v}</div>' for k, v in G.items()) + "</div>",
 """.gl{position:relative;display:inline-block;vertical-align:top;background:var(--color-slate);color:var(--color-foam);height:38px;border-radius:0 0 var(--radius-pill) var(--radius-pill);font:400 var(--text-ui)/1 var(--font-text);white-space:nowrap}
.gl:before,.gl:after{content:"";position:absolute;top:0;width:10px;height:10px}.gl:before{left:-10px;background:radial-gradient(circle at 0 100%,transparent 9.5px,var(--color-slate) 10px)}.gl:after{right:-10px;background:radial-gradient(circle at 100% 100%,transparent 9.5px,var(--color-slate) 10px)}
.gl .k{display:none;align-items:center;gap:10px;height:100%;padding:0 16px 0 12px;position:relative;overflow:hidden;border-radius:inherit}.gl b{font-weight:600}.gl .m{color:var(--color-mist)}.gl .v{font:500 12px/1 var(--font-time);margin-left:8px}
.gl img{width:24px;height:24px;border-radius:8px;object-fit:cover;image-rendering:pixelated}.gl .hd{align-self:flex-end;width:40px;height:34px;overflow:hidden}.gl .k-done .hd{display:flex;align-items:flex-end}.gl .k-done .hd>*{flex:none;margin-bottom:-14px}.gl .ok{color:var(--color-mint)}
.gl em{width:9px;height:9px;border-radius:5px;background:var(--color-garibaldi);margin-left:4px}.gl s{display:grid;place-items:center;width:24px;height:24px;border-radius:12px;background:var(--color-gold);color:var(--color-ink)}
.gl u{position:absolute;left:0;bottom:0;height:3px;width:73%;background:var(--color-gold)}.gl .bars{display:flex;align-items:center;gap:3px;margin-left:10px;height:18px}.gl .bars i{width:3px;background:var(--color-gold);border-radius:2px;height:8px;animation:bar 1s ease-in-out infinite alternate}.gl .bars i:nth-child(2){height:16px;animation-delay:-.3s}.gl .bars i:nth-child(3){height:11px;animation-delay:-.6s}.gl .bars i:nth-child(4){height:6px;animation-delay:-.8s}
@keyframes bar{to{transform:scaleY(.5)}}@media (prefers-reduced-motion:reduce){.gl .bars i{animation:none}}
.gl[data-kind="rest"]{width:132px;height:30px;border-radius:0 0 15px 15px}.gl .k-rest{padding:0 14px 0 10px;gap:4px;justify-content:space-between}.gl .zz{margin-top:3px}
.gl[data-kind="clock"]{width:132px;height:30px;border-radius:0 0 15px 15px}.gl .k-clock{justify-content:space-between;padding:0 14px}
.gl[data-kind="dot"]{width:38px;border-radius:19px;margin-top:4px}.gl[data-kind="dot"]:before,.gl[data-kind="dot"]:after{display:none}.gl .k-dot{padding:0;justify-content:center}.gl .ring{width:24px;height:24px;border-radius:12px;background:conic-gradient(var(--color-gold) 62%,var(--color-slate-3) 0);-webkit-mask:radial-gradient(circle,transparent 8px,#000 8.5px);mask:radial-gradient(circle,transparent 8px,#000 8.5px)}
""" + "".join(f'.gl[data-kind="{k}"] .k-{k}{{display:flex}}' for k in G), 380, 60, [dict(name="kind", type="enum", options=list(G))])

if __name__ == "__main__":
    json.dump(C, open("components.json", "w"))
    print(len(C), "components;", [c["name"] for c in C])
    import frames; frames.write(fill)
