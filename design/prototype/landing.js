// One dive. Pebble swims down the page with you, and the nav island changes with the depth.
import { Spring, onFrame, clamp, mix, reduced } from './springs.js';
import * as Sound from './audio.js';
import { Record, ring, tide, kelp } from './record.js';
import { Scene } from './scene.js';
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const still = reduced(), dpr = Math.min(2, devicePixelRatio || 1);
let vw = innerWidth, vh = innerHeight; const mouse = { x: vw / 2, y: vh / 2 };
addEventListener('pointermove', e => { mouse.x = e.clientX; mouse.y = e.clientY; });
const clock = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const box = e => e.getBoundingClientRect();
function fitCanvas(c) { const b = c.getBoundingClientRect(), w = Math.round(b.width * dpr), h = Math.round(b.height * dpr); if (c.width !== w || c.height !== h) { c.width = w; c.height = h; } const g = c.getContext('2d'); g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, b.width, b.height); return [g, b.width, b.height]; }
function size() { vw = innerWidth; vh = innerHeight; document.body.style.setProperty('--z', Math.min(1, (vw - 40) / 690).toFixed(3)); }
addEventListener('resize', size); size();

// A row of choices with a sliding marker
function seg(el, start, pick) {
  const b = $$('button', el), m = $('i', el), x = new Spring(0), w = new Spring(0); let at = -1;
  const set = (i, quiet) => { at = i; b.forEach((e, k) => { e.classList.toggle('on', k === i); e.setAttribute('aria-pressed', k === i); }); x.aim(b[i].offsetLeft); w.aim(b[i].offsetWidth); if (quiet) { x.jump(x.to); w.jump(w.to); } pick(i, quiet); };
  b.forEach((e, i) => e.onclick = () => { set(i); el.dataset.used = 1; }); onFrame(dt => { x.step(dt); w.step(dt); m.style.transform = `translateX(${x.x}px)`; m.style.width = w.x + 'px'; });
  requestAnimationFrame(() => set(start, true)); document.fonts.ready.then(() => set(at < 0 ? start : at, true)); return { set, get at() { return at; } };
}

// ---------------------------------------------------------------- surface
const h1 = $('#top h1'); const letters = [];
'Keep your|day afloat'.split('|').forEach((line, l) => { if (l) h1.append(document.createElement('br')); [...line].forEach(ch => { const s = document.createElement('span'); s.textContent = ch === ' ' ? ' ' : ch; s.ariaHidden = 'true'; h1.append(s); const i = letters.length; letters.push({ s, i, y: new Spring(still ? 0 : 1.6), at: .15 + i * .045 }); }); });
const sea = new Scene($('#sea'), { fish: 5 }), dive = new Spring(0, 'drift'); let born = 0;
const sky = () => { // where the painted waterline sits on screen, given how far we have dived
  const s = Math.max(vw / 480, vh * 1.12 / 242), top = vh * .62 - 155 * s, d = clamp(scrollY / (vh * 1.02)); return { s, y: top - d * vh * .78, line: vh * .62 - d * vh * .78, d };
};

// ---------------------------------------------------------------- Pebble, the diver
const diver = $('#diver'), pb = $('.pb', diver); let slots = [], dock = null, scale = 3, mood = null, moodEnd = 0;
const px = new Spring(vw / 2), py = new Spring(vh * .5), air = []; px.k = py.k = 95; px.z = py.z = .82; let face = 1, boost = 0;
const sprite = (state, k, flip) => { if (pb.dataset.state !== state) pb.dataset.state = state; if (+pb.dataset.scale !== k) pb.dataset.scale = k; pb.style.transform = flip < 0 ? 'scaleX(-1)' : ''; };
$$('.slot[data-pebble]').forEach(e => { const a = ATLAS[e.dataset.pebble] || ATLAS.idle, k = Math.max(1, e.dataset.scale - (vw < 700 ? 1 : 0)); // one step smaller on a phone
  e.style.width = a.width * k + 'px'; e.style.height = a.height * k + 'px'; slots.push({ e, state: ATLAS[e.dataset.pebble] ? e.dataset.pebble : 'music', k }); });
export const puff = (x, y, n, spread = 40) => { if (still) return; for (let i = 0; i < n; i++) air.push({ x: x + (Math.random() - .5) * spread, y: y + (Math.random() - .5) * spread * .5, r: 2 + Math.random() * 6, v: 60 + Math.random() * 110, p: Math.random() * 6, l: 1 }); };
const feel = (state, s) => { mood = state; moodEnd = performance.now() + s * 1000; };
pb.onclick = () => { const b = box(pb); puff(b.left + b.width / 2, b.top + b.height / 3, 16, 80); feel(dock?.state === 'sleep' ? 'wave' : 'celebrate', 2.2); py.v -= 420; };
function pilot(dt, t) {
  const { line, d } = sky(); // the raft slot rides the waterline
  $('#raft').style.top = line - ATLAS.float.height * slots[0].k + 22 + 'px';
  $('#time .slot').style.top = waterY(vw * .84) - ATLAS.float.height * (vw < 700 ? 1 : 2) + 12 + 'px';
  let best = null, score = 1e9; for (const s of slots) { const b = box(s.e), c = b.top + b.height / 2, away = Math.abs(c - vh * .55); const ok = s.e.id === 'raft' ? d < .3 : c > vh * .14 && c < vh * 1.02; if (ok && away < score) { best = s; score = away; } }
  if (best !== dock) { dock = best; boost = 1; }
  const a = ATLAS[pb.dataset.state], w = a.width * scale, h = a.height * scale; let tx, ty;
  if (dock) { const b = box(dock.e); tx = b.left + b.width / 2; ty = b.top + b.height; } else { const p = scrollY / vh; tx = vw * (.5 + .4 * Math.sin(p * 1.9)); ty = vh * (.56 + .06 * Math.sin(t * .9)); } // no job: swim a lazy S
  // When docked, scrolling moves Pebble with the page; the spring only covers the remaining distance.
  if (still) { px.jump(tx); } else px.aim(tx).step(dt); if (still || (dock && boost < .02)) py.jump(ty); else py.aim(ty).step(dt);
  const far = Math.hypot(px.x - tx, (py.x - ty) * .8), swim = !dock || far > 70; boost = dock ? (far < 10 ? 0 : 1) : 1;
  if (Math.abs(px.v) > 30) face = Math.sign(px.v);
  const k = swim ? 3 : dock.k; scale = vw < 700 ? Math.max(2, k - 1) : k; if (dock && !swim && vw < 700) scale = k;
  const now = performance.now(); const dry = box($('#agents')).top < vh * .5 && box($('#agents')).bottom > vh * .6; sprite(swim && d > .02 ? (dry ? 'walk' : 'swim') : mood && now < moodEnd ? mood : dock ? dock.state : 'swim', scale, swim ? face : 1);
  const tilt = swim ? clamp((py.v * .02) * face, -22, 22) : 0, bob = !swim && dock?.state === 'float' ? Math.sin(t * 1.7) * 4 : 0;
  const A = ATLAS[pb.dataset.state]; diver.style.transform = `translate(${Math.round(px.x - A.width * scale / 2)}px,${Math.round(py.x - A.height * scale + bob)}px) rotate(${tilt}deg)`;
  if (swim && !dry && d > .3 && Math.random() < dt * 9) puff(px.x + face * 60, py.x - 60, 1, 14); if (dock?.state === 'sleep' && Math.random() < dt * 1.1) puff(px.x - 70, py.x - 74, 1, 6);
}

// ---------------------------------------------------------------- nav island
const nav = $('#nav'), nw = new Spring(0); let mode = '', navHover = false, answered = false; nav.onpointerenter = () => navHover = true; nav.onpointerleave = () => navHover = false; nav.onfocusin = () => navHover = true; nav.onfocusout = () => navHover = false;
function steer(dt) {
  const mid = id => { const b = box($(id)); return b.top < vh * .45 && b.bottom > vh * .45; };
  const m = navHover ? 'links' : mid('#music') ? 'music' : mid('#agents') ? 'agents' : mid('#time') ? 'time' : 'links';
  if (m !== mode) { mode = m; $$('#nav .n').forEach(n => n.classList.toggle('on', n.dataset.n === m)); }
  nw.aim($(`#nav [data-n=${mode}]`).offsetWidth, 'surface'); if (!nw.x) nw.jump(nw.to); nw.step(dt); nav.style.width = nw.x + 'px';
}

// ---------------------------------------------------------------- one shape, four sizes
const DIM = [[132, 30, 15], [175, 38, 19], [156, 38, 19], [680, 236, 32]], sw = new Spring(132), sh = new Spring(30), sr = new Spring(15), so = new Spring(0);
const sizes = seg($('#sseg'), 0, (i, q) => { const [w, h, r] = DIM[i], k = w > sw.to ? 'surface' : 'settle'; sw.aim(w, k); sh.aim(h, k); sr.aim(r, k); so.aim(i === 2 ? 1 : 0); if (q) [sw, sh, sr].forEach(s => s.jump(s.to)); $$('#shape .ov > .m').forEach((m, n) => m.classList.toggle('on', n === i)); });
let cycle = 0;

// ---------------------------------------------------------------- music
const rec = new Record(), cover = Object.assign(new Image(), { src: IMG.cover_low_tide }); rec.cover = cover; rec.arm.jump(.3);
const mini = new Record(); mini.cover = cover; const vz = [0, 0, 1].map(v => new Spring(v, 'settle')); let loud = false, grab = null, R = { x: 0, y: 0, r: 100 };
seg($('#vseg'), 2, i => vz.forEach((s, k) => s.aim(k === i ? 1 : 0)));
$('#play').onclick = () => { loud = !loud; loud ? Sound.play() : Sound.pause(); $('#play span').textContent = loud ? 'Pause' : 'Play Low Tide'; if (loud) feel('dance', 2.4); };
const mcv = $('#stagecv'); const ang = e => Math.atan2(e.clientY - box(mcv).top - R.y, e.clientX - box(mcv).left - R.x);
mcv.onpointermove = e => { const b = box(mcv), near = Math.hypot(e.clientX - b.left - R.x, e.clientY - b.top - R.y) < R.r; mcv.style.cursor = grab ? 'grabbing' : near ? 'grab' : ''; if (!grab) return; let d = ang(e) - grab.a; if (d > Math.PI) d -= 6.283; if (d < -Math.PI) d += 6.283; const n = performance.now(), v = d / Math.max(.004, (n - grab.t) / 1000); rec.angle += d; rec.rate.x = clamp(v / 3.49, -6, 6); Sound.scratch(v); grab = { a: ang(e), t: n }; };
mcv.onpointerdown = e => { if (Math.hypot(e.clientX - box(mcv).left - R.x, e.clientY - box(mcv).top - R.y) < R.r) { grab = { a: ang(e), t: performance.now() }; rec.held = true; mcv.setPointerCapture(e.pointerId); } }; mcv.onpointerup = () => { grab = null; rec.held = false; };

// ---------------------------------------------------------------- pouch
const cards = $$('.card').map((e, i) => ({ e, home: [[40, 330], [250, 352], [462, 322]][i], x: new Spring([40, 250, 462][i]), y: new Spring(620 + i * 90), s: new Spring(1, 'nudge'), r: new Spring([-5, 3, 7][i], 'nudge'), rest: [-5, 3, 7][i], i, on: false }));
const gulp = new Spring(0, 'nudge');
cards.forEach(c => {
  c.e.onpointerdown = e => { const z = +getComputedStyle(document.body).getPropertyValue('--z') || 1; c.d = { x: e.clientX / z - c.x.x, y: e.clientY / z - c.y.x, z, px: e.clientX }; c.s.aim(1.07); c.e.style.zIndex = 5; c.e.setPointerCapture(e.pointerId); };
  c.e.onpointermove = e => { if (!c.d) return; c.x.jump(e.clientX / c.d.z - c.d.x); c.y.jump(e.clientY / c.d.z - c.d.y); c.r.aim(clamp((e.clientX - c.d.px) * 1.1, -16, 16)); c.d.px = e.clientX; gulp.aim(c.y.x < 200 ? .5 : 0); };
  c.e.onpointerup = () => { if (!c.d) return; c.d = null; c.e.style.zIndex = ''; c.r.aim(c.rest); c.s.aim(1); c.y.x < 200 ? eat(c) : (c.x.aim(c.home[0]), c.y.aim(c.home[1])); gulp.aim(0); };
});
function eat(c) { // the file drops in, the row makes room, Pebble catches the paper
  c.s.aim(0, 'settle'); c.x.aim(270, 'settle'); c.y.aim(80, 'settle'); gulp.v = 14; feel('catch', 1.6); const row = $('#mouth .row'), t = $('.ft', c.e).cloneNode(true);
  setTimeout(() => { const first = $$('.ft', row).map(e => [e, box(e).left]); row.prepend(t); if (row.children.length > 4) row.lastElementChild.remove(); first.forEach(([e, x]) => e.isConnected && e.animate([{ transform: `translateX(${x - box(e).left}px)` }, { transform: 'none' }], { duration: 520, easing: 'cubic-bezier(.2,1.2,.3,1)' })); t.animate([{ transform: 'scale(.2)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 480, easing: 'cubic-bezier(.25,1.6,.4,1)' }); }, 160);
  setTimeout(() => { c.x.jump(c.home[0]); c.y.jump(640); c.s.jump(1); c.y.aim(c.home[1], 'surface'); }, 1700);
}

// ---------------------------------------------------------------- agents
const code = $('#ask code'), cmd = code.textContent; let typed = false;
function type() { typed = true; if (still) return; code.innerHTML = '<span></span><i></i>'; const s = $('span', code); [...cmd].forEach((ch, i) => setTimeout(() => { s.textContent += ch; if (i === cmd.length - 1) setTimeout(() => $('i', code)?.remove(), 900); }, 260 + i * 24)); }
$('#ask').addEventListener('click', e => {
  const b = e.target.closest('.btn'); if (b) { e.preventDefault(); const yes = /Allow/.test(b.textContent); $('#ask .res b').textContent = yes ? 'Migration finished' : 'Claude stopped there'; $('#ask .res span').textContent = yes ? '4 tables changed on staging. Claude is carrying on.' : 'Nothing was run. It is waiting for your next message.'; $('#ask').classList.add('done'); answered = true; $('#nq').textContent = yes ? 'Claude is done' : 'Claude stopped'; $('#ndot').style.background = yes ? 'var(--color-mint)' : 'var(--color-mist)'; if (yes) { feel('celebrate', 3); const q = box(pb); puff(q.left + q.width / 2, q.top + 60, 22, 160); } }
  if (e.target.closest('.res button')) { $('#ask').classList.remove('done'); $('#nq').textContent = 'Claude needs an answer'; $('#ndot').style.background = ''; type(); }
});
$$('a[href="#"]').forEach(a => a.addEventListener('click', e => e.preventDefault()));

// ---------------------------------------------------------------- time
const N = 90, wave = new Float32Array(N), wv = new Float32Array(N), lev = new Spring(.5, 'drift'); let total = 1500, left = 1104;
seg($('#tseg'), 1, (i, q) => { if (q) return; total = [5, 25, 50][i] * 60; left = total; for (let k = 0; k < N; k++) wv[k] += Math.sin(k * .3) * 160; });
const waterY = x => { const i = clamp(x / vw) * (N - 1), a = Math.floor(i), f = i - a; return lev.x * vh + mix(wave[a], wave[Math.min(a + 1, N - 1)], f); };
function water(dt, t) {
  const s = $('#time'), b = box(s); if (b.top > vh || b.bottom < 0) return; left -= dt * (still ? 1 : 12); if (left < 0) { left = total; feel('celebrate', 2); }
  lev.aim(mix(.86, .3, clamp(left / total))).step(dt); const my = mouse.y - b.top;
  if (Math.abs(my - waterY(mouse.x)) < 40) { const k = Math.round(mouse.x / vw * (N - 1)); const f = (mouse.y - (water.my ?? mouse.y)) * 9; for (let q = -4; q <= 4; q++) if (wv[k + q] !== undefined) wv[k + q] += f * Math.cos(q * .35); } water.my = mouse.y;
  for (let q = 0; q < 2; q++) { for (let i = 0; i < N; i++) wv[i] += ((wave[Math.max(0, i - 1)] + wave[Math.min(N - 1, i + 1)] - 2 * wave[i]) * 300 - wave[i] * 9 - wv[i] * 1.6) * dt / 2; for (let i = 0; i < N; i++) wave[i] = clamp(wave[i] + wv[i] * dt / 2, -70, 70); }
  const pts = []; const [g, w, h] = fitCanvas($('#line')); g.beginPath(); for (let i = 0; i < N; i++) { const x = i / (N - 1) * w, y = lev.x * vh + wave[i] + Math.sin(i * .22 + t * 1.3) * 7 + Math.sin(i * .09 - t * .8) * 6; pts.push(`${x.toFixed(1)}px ${y.toFixed(1)}px`); i ? g.lineTo(x, y) : g.moveTo(x, y); }
  g.strokeStyle = '#E2AE2E'; g.lineWidth = 6; g.stroke(); $('#time .wa').style.clipPath = `polygon(${pts.join(',')},100% 100%,0 100%)`;
}

// ---------------------------------------------------------------- numbers, floor
const seen = new IntersectionObserver(es => es.forEach(e => { if (!e.isIntersecting) return; seen.unobserve(e.target); if (e.target.id === 'ask') return type(); const n = e.target, to = +n.dataset.to, from = +(n.dataset.from ?? 0), dec = /\./.test(n.dataset.to) ? 1 : 0, s = new Spring(from, 'drift'); s.k = 80; s.aim(to); if (still) return; const stop = onFrame(dt => { s.step(dt); n.textContent = Math.max(0, s.x).toFixed(dec); if (s.still) { n.textContent = n.dataset.to; stop(); } }); }), { threshold: .6 });
$$('[data-to]').forEach(e => seen.observe(e)); seen.observe($('#ask'));
const dark = new Scene($('#nightcv'), { src: IMG.night_cove, fish: 0 }); $('#sun').onclick = () => { const on = sea.night.to < .5; sea.night.aim(on ? 1 : 0); $('#stage').classList.toggle('night', on); feel(on ? 'sleep' : 'wave', 2.4); };
const floor = new Scene($('#floorcv'), { src: IMG.sea_floor, line: 92, fish: 3, rays: false });
const live = []; // turtle, jellyfish and seal cross the page at their own depth
[['jelly', '#light', .8, .84, 0, 3], ['turtle', '#sizes', .1, .84, 26, 3], ['turtle', '#floor', .2, .42, 30, 3], ['jelly', '#floor', .82, .5, 0, 2], ['seal', '#pouch', .7, .9, 34, 3]].forEach(([k, at, x, y, v, s]) => { if (!ATLAS[k]) return; const e = document.createElement('span'); e.className = 'pb'; e.dataset.state = k; e.dataset.scale = s; e.ariaHidden = 'true'; Object.assign(e.style, { position: 'absolute', left: 0, top: y * 100 + '%', pointerEvents: 'none', zIndex: 1 }); $(at).style.overflow = 'clip'; $(at).append(e); live.push({ e, x: x * vw, v, w: ATLAS[k].width * s, k, p: x * 9 }); });

// ---------------------------------------------------------------- every frame
onFrame((dt, t) => {
  if (still) t = 0; // ambient motion stops, direct actions still work
  const onTop = scrollY < vh * 2.2; born += dt;
  if (onTop) {
    const S = sky(), c = $('#sea'); sea.draw(dt); c.style.width = 480 * S.s + 'px'; c.style.height = 242 * S.s + 'px'; c.style.transform = `translate(${(vw - 480 * S.s) / 2 - (mouse.x / vw - .5) * 14}px,${S.y}px)`;
    const sn = $('#sun').style; sn.width = sn.height = 36 * S.s + 'px'; sn.transform = `translate(${(vw - 480 * S.s) / 2 + 60 * S.s}px,${S.y + 75 * S.s}px)`;
    letters.forEach(l => { if (born > l.at) l.y.aim(0, 'surface'); l.y.step(dt); const bob = still ? 0 : Math.sin(t * 1.15 + l.i * .42) * 5; l.s.style.transform = `translateY(calc(${l.y.x}em + ${bob}px)) rotate(${still ? 0 : Math.sin(t * .9 + l.i * .5) * .9}deg)`; });
    h1.style.transform = `translateY(${-S.d * vh * .42}px)`; h1.style.opacity = clamp(1.25 - S.d * 1.7);
    const p = clamp((scrollY - vh * .55) / (vh * .55)); $('#cta').style.transform = `translateY(${-p * vh * .22}px)`; $('#cta').style.opacity = 1 - p * 1.3;
    const [g, w, h] = fitCanvas($('#sink')), q = clamp((scrollY - vh * .75) / (vh * .5)); // the light goes as you sink
    const end = S.y + 242 * S.s, gr = g.createLinearGradient(0, end - 95 * S.s, 0, end - 8 * S.s); gr.addColorStop(0, 'rgba(14,74,59,0)'); gr.addColorStop(1, '#0E4A3B'); g.globalAlpha = clamp(S.d * 4); g.fillStyle = gr; g.fillRect(0, 0, w, h); g.globalAlpha = 1; if (q > .6) { g.globalAlpha = (q - .6) / .4; g.fillStyle = '#0E4A3B'; g.fillRect(0, 0, w, h); g.globalAlpha = 1; }
  }
  pilot(dt, t); steer(dt); water(dt, t);
  if (box($('#morph')).top < vh && box($('#morph')).bottom > 0) { sw.step(dt); sh.step(dt); sr.step(dt); so.step(dt); const s = $('#shape').style; s.width = sw.x + 'px'; s.height = sh.x + 'px'; s.marginLeft = -sw.x / 2 + 'px'; s.borderRadius = `0 0 ${sr.x}px ${sr.x}px`; $('#sat').style.transform = `translateX(${(sw.x / 2 - 19) + so.x * 48}px) scale(${mix(.5, 1, clamp(so.x, 0, 1.1))})`; $('#sat').style.opacity = clamp(so.x * 3); cycle += dt; if (cycle > 2.4 && !$('#sseg').dataset.used && !still) { cycle = 0; sizes.set((sizes.at + 1) % 4); } }
  const mb = box($('#music')), b = Sound.bands(40, t, true); if (mb.top < vh && mb.bottom > 0) {
    const [g, w, h] = fitCanvas(mcv), narrow = w < 900; vz.forEach(s => s.step(dt)); rec.lift.to = loud ? 0 : .0; rec.arm.aim(.3 + (t % 200) / 400); rec.step(dt, !still);
    R = narrow ? { x: w * .5, y: h * .68, r: Math.min(w * .3, 150) } : { x: Math.min(w * .64, w / 2 + 230), y: h * .47, r: Math.min(h * .29, w * .17) };
    if (vz[1].x > .01) { g.save(); g.translate(0, h - 340); g.scale(1, 1.5); tide(g, w, 226, b, t, clamp(vz[1].x)); g.restore(); }
    if (vz[0].x > .01) ring(g, R.x, R.y, R.r, b, clamp(vz[0].x));
    rec.draw(g, R.x, R.y, R.r * 2, { level: b[1], dpr });
    if (vz[2].x > .01) { g.save(); g.translate(0, h); g.scale(2.6, 2.6); g.translate(0, -236); kelp(g, w / 2.6, 236, b, t, dt, clamp(vz[2].x)); g.restore(); }
  }
  if (mode === 'music') { mini.step(dt, !still); const c = $('#nrec').getContext('2d'); c.setTransform(2, 0, 0, 2, 0, 0); c.clearRect(0, 0, 34, 34); mini.draw(c, 17, 17, 32, { arm: 0 }); const n = $('#nbar').getContext('2d'); n.clearRect(0, 0, 72, 40); n.fillStyle = '#E2AE2E'; for (let i = 0; i < 6; i++) { const v = 5 + Math.min(1, b[i * 5 + 1] * 1.5) * 33; n.beginPath(); n.roundRect(i * 12, 20 - v / 2, 7, v, 3.5); n.fill(); } }
  const pbx = box($('#pouch')); if (pbx.top < vh && pbx.bottom > 0) { if (pbx.top < vh * .45) cards.forEach(c => { if (!c.on) { c.on = true; setTimeout(() => c.y.aim(c.home[1], 'surface'), c.i * 110); } }); gulp.step(dt); $('#mouth').style.transform = `scaleY(${1 + gulp.x * .06}) scaleX(${1 - gulp.x * .015})`; cards.forEach(c => { c.x.step(dt); c.y.step(dt); c.s.step(dt); c.r.step(dt); const bob = c.d ? 0 : Math.sin(t * 1.2 + c.i * 2) * 5; c.e.style.transform = `translate(${c.x.x}px,${c.y.x + bob}px) rotate(${c.r.x}deg) scale(${Math.max(0, c.s.x)})`; }); }
  $$('.clk').forEach(e => { const c = clock(Math.ceil(left)); if (e.textContent !== c) e.textContent = c; });
  const nb = box($('#light')); if (nb.top < vh && nb.bottom > 0) { dark.draw(dt); const c = $('#nightcv').style, s = Math.max(vw / 480, nb.height * .8 / 270); c.width = 480 * s + 'px'; c.height = 270 * s + 'px'; c.left = (vw - 480 * s) / 2 + 'px'; }
  const fb = box($('#floor')); if (fb.top < vh) { floor.draw(dt); const c = $('#floorcv'), s = Math.max(vw / 480, 3); c.style.width = 480 * s + 'px'; c.style.height = 240 * s + 'px'; c.style.left = (vw - 480 * s) / 2 + 'px'; }
  live.forEach(l => { if (!still) l.x += l.v * dt; if (l.x > vw + 40) l.x = -l.w - 40; l.e.style.transform = `translate(${Math.round(l.x)}px,${Math.round(Math.sin(t * .8 + l.p) * (l.k === 'jelly' ? 34 : 14))}px)`; });
  const [g] = fitCanvas($('#air')); for (let i = air.length; i--;) { const p = air[i]; p.y -= p.v * dt; p.p += dt * 4; p.l -= dt * .45; if (p.l <= 0) { air.splice(i, 1); continue; } g.strokeStyle = `rgba(244,248,241,${p.l * .8})`; g.lineWidth = 2; g.beginPath(); g.arc(p.x + Math.sin(p.p) * 6, p.y, p.r, 0, 7); g.stroke(); }
});
if (location.search === '?still') born = 9;
