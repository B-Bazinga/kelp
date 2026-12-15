// The island, working. Click it, drag the record, drop the file, answer the agent.
import { Spring, onFrame, clamp, mix, reduced } from './springs.js';
import * as Sound from './audio.js';
import { Record, ring, tide, kelp } from './record.js';
import { Scene } from './scene.js';
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];

const SIZE = { rest: [132, 30, 15], music: [196, 38, 19], timer: [176, 38, 19], waiting: [248, 38, 19], done: [188, 38, 19], drop: [262, 64, 26], open: [680, 236, 32] };
const TABS = ['now', 'pouch', 'time', 'agents', 'home'];
const TAB_FOR = { music: 'now', timer: 'time', waiting: 'agents', drop: 'pouch', done: 'home', rest: 'home' };
const TRACKS = [
  { name: 'Low Tide', by: 'Marrow Bay', len: 238, art: IMG.cover_low_tide, words: ['Rope on the mooring', 'Let the slow water hold you', 'Morning will find us', 'Right where we were', 'Salt on the window', 'Nothing to carry now'] },
  { name: 'Night Swim', by: 'Marrow Bay', len: 201, art: IMG.night_cove, words: ['Lamp on the far pier', 'Count every second wave', 'Green light in my hands', 'We were never cold', 'Float until it fades', 'Float until it fades'] },
  { name: 'Sea Floor', by: 'Marrow Bay', len: 264, art: IMG.sea_floor, words: ['Down where the light bends', 'Sand keeps no calendar', 'Every stone a letter', 'Read them back to me', 'Slow as a starfish', 'Slow is enough'] },
];
const art = TRACKS.map(t => Object.assign(new Image(), { src: t.art }));

// ---------------------------------------------------------------- state
let view = 'rest', tab = 'now', split = false, speed = 1, hover = false;
let playing = true, sound = false, track = 0, pos = 102, viz = 0; // viz: 0 ring, 1 tide, 2 kelp
let total = 1500, left = 1104, ticking = true;
const w = new Spring(132), h = new Spring(30), r = new Spring(15), press = new Spring(0, 'nudge');
const sat = new Spring(0), open = new Spring(0, 'settle'), thumb = new Spring(0, 'surface'), words = new Spring(0, 'surface');
const dx = new Spring(0), dy = new Spring(19), ds = new Spring(0), armA = new Spring(0, 'settle'), level = new Spring(0, 'drift');
const vz = [new Spring(1, 'settle'), new Spring(0, 'settle'), new Spring(0, 'settle')];
const rec = new Record(); rec.cover = art[0];
const cv = $('#cv'), g = cv.getContext('2d'), dpr = Math.max(2, devicePixelRatio || 1); cv.width = 800 * dpr; cv.height = 340 * dpr;

const clock = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const pebble = (el, state) => { const p = el.matches('.pb') ? el : $('.pb', el); if (p.dataset.state !== state) p.dataset.state = state; };

// ---------------------------------------------------------------- moving between sizes
export function go(next, t) {
  const bigger = SIZE[next][0] >= w.to, kind = bigger ? 'surface' : 'settle', [W, H, R] = SIZE[next];
  if (t) setTab(t, next !== 'open' || view !== 'open');
  view = next; w.aim(W, kind); h.aim(H, kind); r.aim(R, kind); open.aim(next === 'open' ? 1 : 0, next === 'open' ? 'surface' : 'settle');
  if (reduced()) { w.jump(W); h.jump(H); r.jump(R); }
  $$('.v').forEach(v => v.classList.toggle('on', v.dataset.v === next)); $('#hit').style.display = next === 'open' ? 'none' : '';
  $$('#ui [data-go]').forEach(b => b.classList.toggle('on', b.dataset.go === next || (b.dataset.go === 'split' && split)));
  placeRecord();
}
function setTab(t, quiet) {
  const from = TABS.indexOf(tab), to = TABS.indexOf(t); if (from === to && $('#' + t).classList.contains('on')) return;
  $('#panels').style.setProperty('--dir', Math.sign(to - from) || 1); tab = t;
  $$('.p').forEach(p => { if (p.id === t) { p.classList.add('from'); p.offsetWidth; p.classList.remove('from'); } p.classList.toggle('on', p.id === t); });
  $$('#bar [data-t]').forEach(b => { b.classList.toggle('on', b.dataset.t === t); b.setAttribute('aria-selected', b.dataset.t === t); });
  quiet ? thumb.jump(to * 44) : thumb.aim(to * 44); placeRecord();
  if (t === 'agents') $('#agents').classList.remove('done');
}
// The little record in the pill and the big one in the panel are the same object. It travels.
function placeRecord() {
  const big = view === 'open' && tab === 'now', small = view === 'music';
  const kind = big ? 'surface' : 'settle';
  if (big) { dx.aim(-222, kind); dy.aim(136, kind); ds.aim(136, kind); } else if (small) { dx.aim(-74, kind); dy.aim(19, kind); ds.aim(27, kind); } else ds.aim(0, 'settle');
  if (!big && !small && view === 'open') dx.aim(-300, 'settle');
  armA.aim(big ? 1 : 0);
}

// ---------------------------------------------------------------- music
function load(i, dir) {
  track = (i + TRACKS.length) % TRACKS.length; const T = TRACKS[track]; pos = 0;
  rec.swap.aim(dir * 260, 'settle'); // the old record slides out...
  setTimeout(() => { rec.cover = art[track]; rec.angle = 0; rec.swap.jump(-dir * 260).aim(0, 'surface'); $$('.tname').forEach(e => e.textContent = T.name); $('#now .sub').textContent = T.by; lines(); }, 150 * speedScale()); // ...and the next one drops in
  Sound.skipBar(dir * 2 + 1);
}
const speedScale = () => 1 / speed;
function lines() { $('#lyr div').innerHTML = TRACKS[track].words.map(l => `<p>${l}</p>`).join(''); words.jump(0); }
function setPlaying(on) { playing = on; $('#now').classList.toggle('paused', !on); if (sound) on ? Sound.play() : Sound.pause(); pebble($('#dj'), on ? DANCE : 'idle'); }
const DANCE = ATLAS.dance ? 'dance' : 'music';
$('#pl').onclick = () => { press.v = 60; setPlaying(!playing); };
$('#nx').onclick = () => load(track + 1, 1); $('#pv').onclick = () => load(track - 1, -1);
$('#vz').onclick = () => { viz = (viz + 1) % 3; vz.forEach((s, i) => s.aim(i === viz ? 1 : 0)); };
$('#snd').onclick = () => { sound = !sound; $('#snd').innerHTML = sound ? ICON.on : ICON.off; sound && playing ? Sound.play() : Sound.pause(); };
const seek = $('#seek');
const seekTo = e => { const b = seek.getBoundingClientRect(); pos = clamp((e.clientX - b.left) / b.width) * TRACKS[track].len; };
seek.onpointerdown = e => { seek.setPointerCapture(e.pointerId); seekTo(e); seek.onpointermove = seekTo; }; seek.onpointerup = () => seek.onpointermove = null;
seek.onkeydown = e => { if (e.key === 'ArrowRight') pos += 5; if (e.key === 'ArrowLeft') pos = Math.max(0, pos - 5); };

// Grab the record and it follows your hand, both ways.
let grab = null;
$('#now').addEventListener('pointerdown', e => {
  const b = $('#clip').getBoundingClientRect(), cx = b.left + 340 + dx.x, cy = b.top + dy.x, d = Math.hypot(e.clientX - cx, e.clientY - cy);
  if (d > 70) return; grab = { cx, cy, a: Math.atan2(e.clientY - cy, e.clientX - cx), t: performance.now() }; rec.held = true; $('#now').setPointerCapture(e.pointerId);
});
$('#now').addEventListener('pointermove', e => {
  if (!grab) return; const a = Math.atan2(e.clientY - grab.cy, e.clientX - grab.cx); let d = a - grab.a; if (d > Math.PI) d -= 2 * Math.PI; if (d < -Math.PI) d += 2 * Math.PI;
  const now = performance.now(), v = d / Math.max(.004, (now - grab.t) / 1000); rec.angle += d; rec.rate.x = clamp(v / 3.49, -6, 6); pos = clamp(pos + d / 3.49, 0, TRACKS[track].len); Sound.scratch(v); grab.a = a; grab.t = now;
});
addEventListener('pointerup', () => { if (grab) { grab = null; rec.held = false; } });

// ---------------------------------------------------------------- timer, and the water inside the panel
const N = 86, sea = new Float32Array(N), seaV = new Float32Array(N);
export const splash = (x, f) => { for (let i = -5; i <= 5; i++) { const k = Math.round(x / 8) + i; if (k >= 0 && k < N) seaV[k] += f * (1 - Math.abs(i) / 6); } };
$$('#len button').forEach(b => b.onclick = () => { $$('#len button').forEach(x => x.classList.toggle('on', x === b)); total = left = +b.textContent * 60; ticking = true; $('#tp').textContent = 'Pause'; pebble($('#raft'), 'float'); splash(310, 130); });
$('#tp').onclick = () => { ticking = !ticking; $('#tp').textContent = ticking ? 'Pause' : 'Carry on'; };
$('#ta').onclick = () => { left = Math.min(left + 300, 5999); total = Math.max(total, left); ticking = true; splash(560, 110); };
$('#raft').onpointerdown = () => { splash(310, 220); bubbles(310, 8); };
function finish() {
  ticking = false; left = 0; pebble($('#raft'), 'celebrate'); bubbles(330, 26); splash(310, 260);
  if (view !== 'open') { $('.dname').textContent = 'Focus is done'; go('done'); setTimeout(() => view === 'done' && go('rest'), 3200 * speedScale()); }
}
const bub = []; export const bubbles = (x, n, y = 220) => { for (let i = 0; i < n; i++) bub.push({ x: x + (Math.random() - .5) * 110, y: y + Math.random() * 24, r: 1.5 + Math.random() * 4, v: 45 + Math.random() * 80, p: Math.random() * 6 }); };

// ---------------------------------------------------------------- pouch
const tiles = () => $$('#pouch .row>div');
const tileX = new Map(); const seat = () => tiles().forEach((t, i) => { const s = tileX.get(t) || new Spring(i * 130.5); s.aim(i * 130.5, 'surface'); tileX.set(t, s); t.style.visibility = i > 4 ? 'hidden' : ''; });
seat(); const file = $('#file'), fx = new Spring(0), fy = new Spring(0), fs = new Spring(1, 'nudge'), fr = new Spring(0, 'nudge'); let drag = null;
file.onpointerdown = e => { drag = { x: e.clientX - fx.x, y: e.clientY - fy.x, back: view === 'open' ? 'rest' : view, px: e.clientX }; file.setPointerCapture(e.pointerId); file.classList.add('drag'); fs.aim(1.08); };
file.onpointermove = e => {
  if (!drag) return; fx.jump(e.clientX - drag.x); fy.jump(e.clientY - drag.y); fr.aim(clamp((e.clientX - drag.px) * .9, -14, 14)); drag.px = e.clientX;
  const near = e.clientY < 190 && Math.abs(e.clientX - innerWidth / 2) < 330; if (near && view !== 'drop') go('drop'); if (!near && view === 'drop') go(drag.back);
};
file.onpointerup = () => { if (!drag) return; const hit = view === 'drop', back = drag.back; drag = null; file.classList.remove('drag'); fr.aim(0); fs.aim(1); if (hit) swallow(); else { fx.aim(0, 'surface'); fy.aim(0, 'surface'); if (view === 'drop') go(back); } };
file.onkeydown = e => { if (e.key === 'Enter') { go('drop'); setTimeout(swallow, 500); } };
function swallow() {
  fs.aim(0, 'settle'); const b = file.getBoundingClientRect(); fx.aim(fx.x + innerWidth / 2 - b.left - b.width / 2, 'settle'); fy.aim(fy.x + 20 - b.top, 'settle');
  pebble($('[data-v=drop]'), ATLAS.catch ? 'catch' : 'celebrate');
  setTimeout(() => {
    const t = tiles()[1].cloneNode(true); $('img', t) && ($('img', t).src = IMG.cove_clear); $('[data-doop-prop=name]', t).textContent = 'harbour-map.png'; $('[data-doop-prop=meta]', t).textContent = 'Image, 2.4 MB';
    tileX.set(t, new Spring(-150)); $('#pouch .row').prepend(t); seat(); go('open', 'pouch');
    setTimeout(() => { pebble($('[data-v=drop]'), 'waiting'); fx.jump(0); fy.jump(0); fs.jump(0).aim(1, 'surface'); }, 700);
  }, 420 * speedScale());
}
$$('#pouch .f button').forEach(b => b.onclick = () => { $$('#pouch .f button').forEach(x => x.classList.toggle('on', x === b)); const k = { Files: ['file', 'image'], Code: ['code'], Text: ['link'], Colours: ['colour'] }[b.textContent]; let n = 0; tiles().forEach(t => { const show = !k || k.includes($('.ft', t).dataset.kind); t.style.transition = 'opacity .18s'; t.style.opacity = show ? 1 : .18; tileX.get(t).aim(show ? n++ * 130.5 : tileX.get(t).to, 'surface'); }); if (!k) seat(); else { tiles().filter(t => t.style.opacity !== '1').forEach(t => tileX.get(t).aim(n++ * 130.5, 'surface')); } });

// ---------------------------------------------------------------- agents and home
$('#agents').addEventListener('click', e => {
  const b = e.target.closest('.btn'); if (!b) return; e.preventDefault(); const yes = /Allow/.test(b.textContent);
  $('#agents .res b').textContent = yes ? 'Migration finished' : 'Claude stopped there'; $('#agents .res span').textContent = yes ? '4 tables changed on staging. Claude is carrying on.' : 'Nothing was run. It is waiting for your next message.';
  pebble($('#agents .res'), yes ? 'celebrate' : 'idle'); $('#agents').classList.add('done'); if (yes) bubbles(400, 18);
  setTimeout(() => { if (view === 'open' && tab === 'agents') { $('.dname').textContent = yes ? 'Claude is done' : 'Stopped'; go('done'); setTimeout(() => view === 'done' && go('rest'), 2600 * speedScale()); } }, 2100 * speedScale());
});
$$('#home .td button').forEach(b => b.onclick = () => b.classList.toggle('ok'));

// ---------------------------------------------------------------- input
$('#hit').onclick = () => go('open', TAB_FOR[view]);
$('#hit').onpointerenter = () => { hover = true; if (view === 'rest') pebble($('#nap'), 'sleep'); }; $('#hit').onpointerleave = () => hover = false; $('#hit').onpointerdown = () => press.aim(1); addEventListener('pointerup', () => press.aim(0));
$$('#bar [data-t]').forEach(b => b.onclick = () => setTab(b.dataset.t));
$$('#ui [data-go]').forEach(b => b.onclick = () => { const k = b.dataset.go; if (k === 'split') { split = !split; go(split ? 'music' : view === 'open' ? 'open' : 'music'); } else { if (k !== 'music') split = false; if (k === 'drop') { go('drop'); setTimeout(swallow, 900 * speedScale()); } else go(k); } });
$('#slow').onclick = () => { speed = speed === 1 ? .2 : 1; $('#slow').classList.toggle('on', speed < 1); $('#slow').setAttribute('aria-pressed', speed < 1); document.body.style.setProperty('--slow', 1 / speed); };
addEventListener('keydown', e => { if (e.key === 'Escape') go(split ? 'music' : playing ? 'music' : 'rest'); if (view === 'open' && /^[1-5]$/.test(e.key)) setTab(TABS[e.key - 1]); if (e.key === ' ' && e.target === document.body) { e.preventDefault(); setPlaying(!playing); } });
addEventListener('pointerdown', e => { if (view === 'open' && !e.target.closest('#clip,#ui,#file')) go(split || (playing && tab === 'now') ? 'music' : tab === 'time' && ticking ? 'timer' : 'rest'); });

// ---------------------------------------------------------------- drawing
function shape(W, H, R) { // hangs from the screen edge, with small inverted corners
  const x = 400 - W / 2, c = Math.min(14, H * .34); R = Math.min(R, H / 2, W / 2); g.beginPath(); g.moveTo(x - c, 0); g.arcTo(x, 0, x, c, c); g.lineTo(x, H - R); g.arcTo(x, H, x + R, H, R); g.lineTo(x + W - R, H); g.arcTo(x + W, H, x + W, H - R, R); g.lineTo(x + W, c); g.arcTo(x + W, 0, x + W + c, 0, c); g.closePath();
}
const scene = new Scene($('#scene')); $('#night').onclick = e => { const on = e.currentTarget.getAttribute('aria-pressed') !== 'true'; e.currentTarget.setAttribute('aria-pressed', on); scene.night.aim(on ? 1 : 0); document.body.classList.toggle('night', on); };
let wasTrack = -1;
onFrame((raw, now) => {
  const dt = raw * speed; scene.draw(dt); const T = TRACKS[track];
  const swell = hover && view !== 'open' ? 8 : 0; press.step(dt); w.step(dt); h.step(dt); r.step(dt); open.step(dt); const o = clamp(open.x);
  const W = w.x + swell - press.x * 10, H = h.x + swell * .3 - press.x * 1.5, R = r.x; scene.look = o;

  if (playing && !rec.held) pos += dt * rec.rate.x; if (pos > T.len) load(track + 1, 1);
  rec.arm.aim(pos / T.len); rec.step(dt, playing); const b = Sound.bands(32, now * speed, playing);
  if (ticking) { left -= dt * 30; if (left <= 0) finish(); } // the demo timer runs thirty times faster than real life
  dx.step(dt); dy.step(dt); ds.step(dt); armA.step(dt); sat.aim(split && view !== 'open' ? 1 : 0, split ? 'surface' : 'settle').step(dt); vz.forEach(s => s.step(dt));

  g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, 800, 340);
  if (sat.x > .01) { // Split: a second activity buds off the pill
    const sx = 400 + W / 2 - 19 + sat.x * 46, q = 19 * Math.min(1, .6 + sat.x * .4); g.fillStyle = '#070B0A'; g.beginPath(); g.arc(sx, 23, q, 0, 7); g.fill();
    const neck = 1 - sat.x * 1.5; if (neck > 0) g.fillRect(sx - 26, 23 - 13 * neck, 26, 26 * neck);
    g.lineWidth = 4; g.strokeStyle = '#202B28'; g.beginPath(); g.arc(sx, 23, 10, 0, 7); g.stroke(); g.strokeStyle = '#E2AE2E'; g.lineCap = 'round'; g.beginPath(); g.arc(sx, 23, 10, -1.57, -1.57 + 6.283 * left / total); g.stroke();
  }
  shape(W, H, R); g.fillStyle = '#070B0A'; g.fill(); g.save(); g.clip();
  const X = 400 - 340, inNow = tab === 'now' ? o : 0;
  if (view === 'open' || o > .02) {
    g.save(); g.translate(X, H - 236);
    if (tab === 'now') { if (vz[1].x > .01) tide(g, 680, 236, b, now * speed, inNow * vz[1].x); if (vz[2].x > .01) kelp(g, 680, 236, b, now * speed, dt, inNow * clamp(vz[2].x)); }
    g.restore();
    if (tab === 'time') water(dt, now * speed, H, X, o);
  }
  if (view === 'timer') { g.fillStyle = '#E2AE2E'; g.fillRect(400 - W / 2, H - 3, W * left / total, 3); }
  if (ds.x > 1) { const x = 400 + dx.x, y = dy.x + rec.swap.x; if (inNow > .1 && vz[0].x > .01 && ds.x > 60) ring(g, 400 + dx.x, dy.x, ds.x / 2, b, inNow * clamp(vz[0].x)); rec.draw(g, x, y, ds.x, { arm: armA.x, level: b[1], dpr }); }
  for (let i = bub.length; i--;) { const p = bub[i]; p.y -= p.v * dt; p.p += dt * 4; g.strokeStyle = `rgba(220,232,223,${clamp(p.y / 70)})`; g.lineWidth = 1.3; g.beginPath(); g.arc(X + p.x + Math.sin(p.p) * 4, p.y, p.r, 0, 7); g.stroke(); if (p.y < 4) bub.splice(i, 1); }
  g.restore();

  $('#clip').style.clipPath = `inset(0 ${Math.max(0, 340 - W / 2)}px ${Math.max(0, 236 - H)}px round 0 0 ${R}px ${R}px)`; const hit = $('#hit'); hit.style.left = 400 - W / 2 + 'px'; hit.style.width = W + 'px'; hit.style.height = H + 'px';
  thumb.step(dt); $('#thumb').style.transform = `translateX(${thumb.x}px) scaleX(${1 + Math.min(.35, Math.abs(thumb.v) / 2600)})`;
  if (view === 'open' && tab === 'now') {
    const p = pos / T.len; $$('#seek i')[1].style.width = p * 100 + '%'; seek.setAttribute('aria-valuenow', Math.round(p * 100)); $('#t0').textContent = clock(pos); $('#t1').textContent = clock(T.len);
    const n = Math.floor(pos / 7) % T.words.length; if (n !== wasTrack) { wasTrack = n; $$('#lyr p').forEach((e, i) => e.classList.toggle('on', i === n)); words.aim(n); } words.step(dt); $('#lyr div').style.transform = `translateY(${18 - words.x * 40}px)`;
  }
  if (view === 'music') mini(b);
  $$('.clk').forEach(e => { const c = clock(Math.max(0, Math.ceil(left))); if (e.textContent !== c) e.textContent = c; });
  if (tab === 'pouch') tiles().forEach(t => { const s = tileX.get(t); s.step(dt); t.style.transform = `translateX(${s.x}px)`; });
  fx.step(dt); fy.step(dt); fs.step(dt); fr.step(dt); if (!drag) fr.aim(0); file.style.transform = `translate(${fx.x}px,${fy.x}px) rotate(${fr.x}deg) scale(${Math.max(0, fs.x)})`;
});
const mc = $('#mini').getContext('2d');
function mini(b) { mc.clearRect(0, 0, 60, 36); mc.fillStyle = '#E2AE2E'; for (let i = 0; i < 6; i++) { const v = 4 + Math.min(1, (b[i * 4 + 1] + b[i * 4 + 2]) * .7) * 30; mc.beginPath(); mc.roundRect(i * 10, 18 - v / 2, 6, v, 3); mc.fill(); } }
function water(dt, t, H, X, o) {
  const full = 160 * clamp(left / total) + 6; level.aim(full).step(dt); const base = H - level.x;
  for (let k = 0; k < 2; k++) { for (let i = 0; i < N; i++) { const a = sea[Math.max(0, i - 1)], c = sea[Math.min(N - 1, i + 1)]; seaV[i] += ((a + c - 2 * sea[i]) * 420 - sea[i] * 18 - seaV[i] * 2.2) * dt / 2; } for (let i = 0; i < N; i++) sea[i] += seaV[i] * dt / 2; }
  const y = i => base - clamp(sea[i], -26, 26) + Math.sin(i * .16 + t * 1.5) * 1.8; g.globalAlpha = o; g.beginPath(); g.moveTo(X - 30, H + 2); g.lineTo(X - 30, y(0)); for (let i = 0; i < N; i++) g.lineTo(X + i * 8, y(i)); g.lineTo(X + 712, y(N - 1)); g.lineTo(X + 712, H + 2); g.fillStyle = '#155B49'; g.fill();
  g.beginPath(); g.moveTo(X - 30, y(0)); for (let i = 0; i < N; i++) g.lineTo(X + i * 8, y(i)); g.lineTo(X + 712, y(N - 1)); g.strokeStyle = '#E2AE2E'; g.lineWidth = 3; g.stroke(); g.globalAlpha = 1;
  const p = $('#raft .pb'), st = ATLAS[p.dataset.state]; $('#raft').style.transform = `translate(${Math.round(338 - st.width / 2)}px,${Math.round(Math.min(y(42), H - 8) - st.height + (p.dataset.state === 'float' ? 12 : 4))}px)`;
}

// ---------------------------------------------------------------- start
lines(); setTab('now', true); setPlaying(true); go('rest'); words.jump(0);
if (location.search === '?still') { document.body.style.setProperty('--slow', .001); $('#ui').style.display = 'none'; setTimeout(() => [w, h, r, open, dx, dy, ds, armA, sat, level, rec.lift, rec.arm, rec.rate, thumb].forEach(s => s.jump(s.to)), 900); } // for exporting pictures
const start = location.hash.slice(1).split(','); if (start[0]) { const [v, t, z] = start; if (z) { viz = +z; vz.forEach((s, i) => s.jump(i === viz ? 1 : 0)); } if (v === 'split') split = true; go(v === 'split' ? 'music' : v, t); } else setTimeout(() => go('music'), 900);
