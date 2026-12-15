from frames import HEAD

STATES = HEAD % ("Kelp: sizes and activities", '''
body{width:1600px;height:1080px;background:var(--color-forest);color:var(--color-foam)}
h1{font-size:60px;line-height:1}h2{font-size:32px;line-height:1.1}
.top{height:640px;background:var(--color-fog) url({{a:cove}}) center top/1600px auto no-repeat;image-rendering:pixelated;color:var(--color-ink);position:relative}
.top h1{position:absolute;left:64px;top:150px}.sz{position:absolute;top:0;display:flex;flex-direction:column;align-items:center}.sz .n{margin-top:12px;font-weight:700;font-size:18px}.sz .d{font:500 12px/1 var(--font-time);color:var(--color-ink);margin-top:6px}
.sp{display:flex;gap:18px}.bot{padding:44px 64px}.gr{display:grid;grid-template-columns:repeat(4,1fr);gap:44px 32px;margin-top:34px}.gr p{margin-top:13px;font-size:17px;font-weight:700}.gr small{display:block;font-size:15px;color:var(--color-fog);font-weight:400;margin-top:3px;line-height:1.4;max-width:300px}
.op{position:absolute;right:64px;top:0}''') + '''<body><section class="top"><h1>One shape,<br>four sizes</h1>
<div class="sz" style="left:74px"><doop-use component="Glance" kind="rest"></doop-use><span class="n">Rest</span><span class="d">132 × 30</span></div>
<div class="sz" style="left:262px"><doop-use component="Glance" kind="timer"></doop-use><span class="n">Glance</span><span class="d">38 tall</span></div>
<div class="sz" style="left:518px"><div class="sp"><doop-use component="Glance" kind="music"></doop-use><doop-use component="Glance" kind="dot"></doop-use></div><span class="n">Split</span><span class="d">Glance + 38</span></div>
<div class="sz op"><doop-use component="PanelNow"></doop-use><span class="n">Open</span><span class="d">680 × 236</span></div></section>
<section class="bot"><h2>What shows in Glance, most urgent first</h2><div class="gr">''' + "".join(
 f'<div><doop-use component="Glance" kind="{k}"></doop-use><p>{t}</p><small>{s}</small></div>' for k, t, s in [
 ("done", "Timer finished", "Pebble celebrates once, then the pill settles."),
 ("waiting", "Agent needs you", "The only time orange appears in the pill."),
 ("mic", "Microphone in use", "Names the app. One click mutes everywhere."),
 ("drop", "Dragging a file", "Opens as the file nears the top edge."),
 ("timer", "Timer running", "The gold line drains with the time left."),
 ("music", "Music", "Bars follow the sound. Off in Light and Still."),
 ("working", "Agent working", "Pebble types. Shows the current step."),
 ("battery", "Device connected", "Stays 2.5 seconds, then steps back.")]) + '''</div></section></body></html>'''

PEBBLE = HEAD % ("Pebble", '''
body{width:1600px;height:1180px;background:var(--color-forest);color:var(--color-foam);position:relative;overflow:hidden}
.sky{height:430px;background:var(--color-fog);color:var(--color-ink);border-bottom:6px solid var(--color-foam)}
h1{position:absolute;left:64px;top:52px;font-size:190px;line-height:.85;color:var(--color-ink)}.sky p{position:absolute;left:72px;top:246px;font-size:21px;line-height:1.45;max-width:470px;color:var(--color-moss)}
.fl{position:absolute;right:90px;top:134px}.wt{position:absolute;right:90px;top:436px;width:620px;height:48px;background:var(--color-forest);opacity:.72}
.gr{display:grid;grid-template-columns:repeat(4,1fr);gap:38px 24px;padding:78px 64px 0}.c{display:grid;grid-template-rows:212px auto}.c .s{display:flex;align-items:flex-end}.c b{font:800 28px/1 var(--font-sign);margin-top:16px;display:block}.c span.w{display:block;margin-top:6px;font-size:16px;color:var(--color-fog)}''') + '''<body><div class="sky"></div><h1>Pebble</h1><div class="sky" style="position:absolute;inset:0 0 auto 0;background:none;border:0"><p>A sea otter who holds your things. Nine animations, four frames each, drawn at about 50 pixels tall.</p></div>
<div class="fl"><doop-use component="Pebble" state="float" scale="5"></doop-use></div><div class="wt"></div><section class="gr">''' + "".join(
 f'<div class="c"><div class="s"><doop-use component="Pebble" state="{k}" scale="4"></doop-use></div><div><b>{t}</b><span class="w">{w}</span></div></div>' for k, t, w in [
 ("idle", "Idle", "Open, nothing happening"), ("music", "Music", "Audio is playing"), ("working", "Working", "An agent is busy"), ("waiting", "Waiting", "Something needs you"),
 ("celebrate", "Celebrate", "A timer or agent finished"), ("sleep", "Sleep", "Resting for a minute"), ("wave", "Wave", "First launch"), ("walk", "Walk", "Moving, and on the website")]) + '''</section></body></html>'''

LANDING = HEAD % ("Kelp: a free dynamic island for Windows", '''
body{width:1440px;background:var(--color-abyss);color:var(--color-foam);overflow-x:hidden}section{position:relative}
h2{font-size:var(--text-title);line-height:.95}.lead{font-size:var(--text-lead);line-height:1.45;text-wrap:balance}
.hero{height:868px;background:#d9e4dc url({{a:cove}}) 0 150px/1440px 810px no-repeat;image-rendering:pixelated;text-align:center;color:var(--color-ink)}
.hero:after{content:"";position:absolute;left:0;right:0;bottom:0;height:170px;background:linear-gradient(transparent,var(--color-forest))}
.nav{position:absolute;left:50%;top:0;transform:translateX(-50%);height:52px;display:flex;align-items:center;gap:28px;padding:0 26px 0 14px;background:var(--color-slate);color:var(--color-foam);border-radius:0 0 26px 26px;font-weight:600;font-size:15px;z-index:3;white-space:nowrap}
.nav a{color:inherit;text-decoration:none}.nav .b{display:flex;align-items:flex-end;gap:8px;height:52px;font:800 21px/52px var(--font-sign)}.nav .b i{width:42px;height:42px;overflow:hidden;display:block}
.hero h1{position:absolute;left:0;right:0;top:88px;font-size:160px;line-height:.98;letter-spacing:-.035em}
.hero .fl{position:absolute;left:534px;top:409px;z-index:2}.hero .wt{position:absolute;left:504px;top:585px;width:36px;height:3px;background:var(--color-foam);z-index:2;box-shadow:108px 9px var(--color-foam),309px 9px var(--color-foam),396px 0 var(--color-foam),60px 15px #9fc3b4,186px 18px #9fc3b4,351px 15px #9fc3b4}
.hero .cp{position:absolute;left:0;right:0;top:652px;color:var(--color-foam);z-index:3}.hero .lead{width:620px;margin:0 auto 26px}.cta{display:flex;gap:14px;justify-content:center}
.size{height:690px;background:var(--color-forest);padding:96px 80px 0}.lad{position:absolute;right:80px;top:96px;width:680px;display:flex;flex-direction:column;align-items:center;gap:40px}.lad>div{border-top:2px solid var(--color-gold);width:680px;display:flex;justify-content:center;gap:18px}
.size h2{width:560px}.size .lead{width:430px;margin-top:26px;color:var(--color-fog)}
.mus{background:linear-gradient(var(--color-forest),var(--color-forest));padding:0 80px 110px}.win{position:relative;height:640px;border-radius:var(--radius-island);overflow:hidden;background:url({{a:cove}}) -400px -360px/1920px auto no-repeat;image-rendering:pixelated;color:var(--color-ink)}
.win .pn{position:absolute;left:50%;top:0;transform:translateX(-50%)}.win h2{position:absolute;left:50%;transform:translateX(-50%);bottom:48px;width:640px;text-align:center;color:var(--color-foam)}.win .pb-at{position:absolute;right:104px;bottom:40px}
.pou{background:var(--color-abyss);height:700px;padding:120px 80px 0;display:grid;grid-template-columns:470px 1fr;gap:80px}.pou .lead{margin-top:26px;color:var(--color-fog)}.pou .st{position:relative}.pou .st>.ed{border-top:2px solid var(--color-gold);width:730px;display:flex;justify-content:center}
.drag{position:absolute;left:92px;top:292px;padding:10px;border-radius:20px;background:var(--color-slate);box-shadow:0 0 0 2px var(--color-gold)}.cur{position:absolute;left:216px;top:412px}
.agt-s{background:var(--color-gold);color:var(--color-ink);height:820px;overflow:hidden}.agt-s h2{position:absolute;left:80px;top:96px;font-size:120px;line-height:.86;letter-spacing:-.03em}.agt-s .lead{position:absolute;left:1010px;top:108px;width:350px}
.agt-s .pa{position:absolute;right:80px;top:408px;width:884px;height:307px}.agt-s .pa>*{zoom:1.3}.agt-s .pb-at{position:absolute;left:108px;bottom:-12px}
.tim{height:860px;background:var(--color-fog);overflow:hidden}.tim .half{position:absolute;left:0;right:0;overflow:hidden}.tim .a{top:0;height:470px;color:var(--color-ink)}.tim .w{top:470px;bottom:0;background:var(--color-forest);color:var(--color-foam);border-top:6px solid var(--color-gold)}
.tim .dg{position:absolute;left:80px;font:600 320px/1 var(--font-time);letter-spacing:-.08em;white-space:nowrap}.tim .a .dg{top:262px}.tim .w .dg{top:-214px}.tim h2{position:absolute;left:80px;top:80px;color:var(--color-ink)}.tim .fl{position:absolute;right:72px;top:352px}
.tim .lead{position:absolute;left:80px;bottom:80px;width:520px}.tim .ch{position:absolute;right:80px;bottom:80px;display:flex;gap:10px}.tim .ch span{width:96px;height:64px;display:grid;place-items:center;border-radius:18px;background:var(--color-forest-2);font:500 22px/1 var(--font-time)}.tim .ch .on{background:var(--color-foam);color:var(--color-ink)}
.wei{background:var(--color-abyss);padding:120px 80px 130px}.wei .hd{display:flex;justify-content:space-between;align-items:flex-end;margin-bottom:56px}.wei .lead{width:500px;color:var(--color-fog)}.wei dl{display:grid;grid-template-columns:1.35fr 1fr 1fr;gap:24px}.wei dl div{padding:30px 32px 32px;border-radius:24px;background:var(--color-forest)}.wei dl .big{grid-row:span 2;background:var(--color-foam);color:var(--color-ink);display:flex;flex-direction:column;justify-content:space-between}
.wei dd{margin:0;font:800 64px/1 var(--font-sign);letter-spacing:-.02em}.wei .big dd{font-size:190px;line-height:.8}.wei .big dd small{font-size:64px}.wei dt{font-size:18px;margin-top:12px;line-height:1.4}
.end{height:890px;background:var(--color-abyss) url({{a:sea_floor}}) 0 170px/1440px 810px no-repeat;image-rendering:pixelated;text-align:center}.end:before{content:"";position:absolute;left:0;right:0;top:168px;height:200px;background:linear-gradient(var(--color-abyss),transparent)}
.end>*{position:relative}.end h2{padding-top:110px;font-size:112px;line-height:.9;letter-spacing:-.03em}.end .lead{width:560px;margin:26px auto 30px}.end code{display:inline-flex;gap:14px;align-items:center;height:56px;padding:0 22px;border-radius:16px;background:var(--color-slate);font:500 16px/1 var(--font-time);color:var(--color-gold)}
.end .sl{position:absolute;left:614px;top:768px}footer{background:var(--color-slate);padding:34px 80px;display:flex;gap:30px;font-size:16px;color:var(--color-mist)}footer b{color:var(--color-foam);margin-right:auto;font:800 22px/1 var(--font-sign)}''') + '''<body>
<section class="hero"><nav class="nav"><span class="b"><i><doop-use component="Pebble" state="idle" scale="1"></doop-use></i>Kelp</span><a href="#">Features</a><a href="#">Agents</a><a href="#">Performance</a><a href="#">GitHub</a></nav>
<h1>Keep your<br>day afloat</h1><div class="fl"><doop-use component="Pebble" state="float" scale="3"></doop-use></div><div class="wt"></div>
<div class="cp"><p class="lead">A free dynamic island for Windows. It holds your music, files, timers and coding agents at the top of your screen.</p><div class="cta"><doop-use component="Button" tone="primary" label="Download for Windows"></doop-use><doop-use component="Button" tone="quiet" label="Read the source"></doop-use></div></div></section>
<section class="size"><h2>One shape,<br>four sizes</h2><p class="lead">A sliver when nothing is happening. A full panel when you reach for it. It never takes your cursor or covers a game.</p>
<div class="lad"><div><doop-use component="Glance" kind="rest"></doop-use></div><div><doop-use component="Glance" kind="timer"></doop-use></div><div><doop-use component="Glance" kind="music"></doop-use><doop-use component="Glance" kind="dot"></doop-use></div><div><doop-use component="PanelTime"></doop-use></div></div></section>
<section class="mus"><div class="win"><div class="pn"><doop-use component="PanelNow"></doop-use></div><h2>Skip the song, not your place</h2><div class="pb-at" style="margin-right:-36px"><doop-use component="Pebble" state="dj" scale="5"></doop-use></div></div></section>
<section class="pou"><div><h2>A pouch for files and copies</h2><p class="lead">Drop something in, switch windows, pull it out. Everything you copied today is in there too, and it never leaves your PC.</p></div>
<div class="st"><div class="ed"><doop-use component="PanelPouch"></doop-use></div><div class="drag"><doop-use component="FileTile" kind="image" name="site-photo.jpg" meta="Image, 3.1 MB"></doop-use></div><span class="cur">{{i:ph:cursor-fill@34}}</span></div></section>
<section class="agt-s"><h2>Your agent has<br>a question</h2><p class="lead">Claude Code, Codex and Gemini CLI report in. When one gets stuck, answer from the island and stay where you are.</p><div class="pa"><doop-use component="PanelAgents"></doop-use></div><div class="pb-at"><doop-use component="Pebble" state="waiting" scale="6"></doop-use></div></section>
<section class="tim"><div class="half a"><div class="dg">18:24</div></div><div class="half w"><div class="dg">18:24</div><p class="lead">Start a timer and the water drops as you work. Glance up, and you know how long is left.</p><div class="ch"><span>5</span><span class="on">25</span><span>50</span></div></div><h2>Watch the time go out</h2><div class="fl"><doop-use component="Pebble" state="float" scale="2"></doop-use></div></section>
<section class="wei"><div class="hd"><h2>Light enough<br>to forget</h2><p class="lead">These are our targets. Measured results replace them with the first release, and a build that misses one does not ship.</p></div>
<dl><div class="big"><dd>35<small> MB</small></dd><dt>Memory at rest, or less</dt></div><div><dd>0.1%</dd><dt>CPU at rest, or less</dt></div><div><dd>50 ms</dd><dt>From click to first frame</dt></div><div><dd>15 MB</dd><dt>Installer size, or less</dt></div><div><dd>0</dd><dt>Accounts, trackers or adverts</dt></div></dl></section>
<section class="end"><h2>Free, open<br>and yours</h2><p class="lead">MIT licensed and written in Rust. Use it, change it, or help build it.</p><div class="cta"><doop-use component="Button" tone="primary" label="Download for Windows"></doop-use><code>winget install kelp</code></div><div class="sl"><doop-use component="Pebble" state="sleep" scale="4"></doop-use></div></section>
<footer><b>Kelp</b><span>GitHub</span><span>Docs</span><span>Releases</span><span>Privacy</span><span>MIT licence</span></footer></body></html>'''
