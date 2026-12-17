// Rules that keep this page smooth:
// 1. Positions are measured once (and again on resize), never while scrolling.
// 2. Scrolling only changes `transform`. Everything else runs in small canvases, at art frame rate, and only while in view.
// 3. Every Pebble lives in its own section. Nothing follows the scroll from the outside.
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const still = matchMedia('(prefers-reduced-motion: reduce)').matches, clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x)), mix = (a, b, t) => a + (b - a) * t;
const root = document.documentElement.style, pic = n => Object.assign(new Image(), { src: `art/${n}.png` });
let vw, vh, PX, dpr, y = scrollY;

// ------------------------------------------------------------ scroll
const lenis = still || !window.Lenis ? null : new Lenis({ lerp: .105, wheelMultiplier: .8, anchors: { duration: 1.5, easing: t => 1 - (1 - t) ** 4 } });
if (lenis) lenis.on('scroll', e => { y = e.scroll; }); else addEventListener('scroll', () => { y = scrollY; }, { passive: true });

// Each part knows where it is on the page and whether it is in view.
const parts = []; const part = (el, tick, pad = 0) => { const p = { el, tick, pad, top: 0, h: 0, on: false }; parts.push(p); return p; };
function measure() {
  fitPixels(); vw = document.documentElement.clientWidth; vh = innerHeight; dpr = devicePixelRatio || 1; PX = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--px'));
  root.setProperty('--dpr', dpr); root.setProperty('--z', Math.min(vw > 1500 ? 1.12 : 1, (vw - 48) / 690).toFixed(3));
  const s = scrollY; for (const p of parts) { const b = p.el.getBoundingClientRect(); p.top = b.top + s; p.h = b.height; p.fit?.(b); }
}
let due; const again = () => { clearTimeout(due); due = setTimeout(measure, 120); };
addEventListener('resize', again); new ResizeObserver(again).observe(document.body);

// ------------------------------------------------------------ Pebble
const sheets = {}, sheet = n => sheets[n] ??= pic(n);
class Otter {
  constructor(cv) {
    const d = cv.dataset; this.cv = cv; this.main = d.pb; this.first = d.first; this.then = d.nowAndThen; this.hops = 'hop' in d;
    this.moves = [this.main, this.first, this.then].filter(Boolean); this.moves.forEach(sheet);
    // Moves cut from one video keep their place, so one runs into the next without a jump.
    const a = this.moves.map(n => ATLAS[n]); this.x = Math.min(...a.map(m => m.x)); this.y = Math.min(...a.map(m => m.y));
    cv.width = Math.max(...a.map(m => m.x + m.width)) - this.x; cv.height = Math.max(...a.map(m => m.y + m.height)) - this.y;
    cv.style.setProperty('--w', cv.width); cv.style.setProperty('--h', cv.height); cv.setAttribute('aria-hidden', 'true');
    this.g = cv.getContext('2d'); this.move = this.first && !still ? this.first : this.main; this.t = 0; this.last = -1; this.wait = 5; this.drawn = '';
    if (this.hops) cv.addEventListener('click', () => this.hop());
  }
  play(n) { this.move = n; this.t = 0; }
  hop(n = 1) { if (this.then) this.play(this.then); if (!still) this.cv.animate([{ transform: 'none' }, { transform: `translateY(${-9 * PX}px)`, easing: 'cubic-bezier(.3,0,.8,.4)' }, { transform: 'none' }].map((k, i) => ({ ...k, transform: i === 1 ? (getComputedStyle(this.cv).transform === 'none' ? '' : getComputedStyle(this.cv).transform + ' ') + k.transform : getComputedStyle(this.cv).transform, easing: k.easing || 'cubic-bezier(.2,.6,.4,1)' })), { duration: 420, iterations: n }); }
  tick(dt) {
    if (!still) this.t += dt; let m = ATLAS[this.move], f = Math.floor(this.t * m.fps);
    if (this.move !== this.main && f >= m.frames) { this.play(this.main); m = ATLAS[this.move]; f = 0; this.wait = 6 + Math.random() * 5; }
    if (this.then && this.move === this.main && (this.wait -= dt) < 0 && f % m.frames === 0) { this.play(this.then); m = ATLAS[this.move]; f = 0; }
    f %= m.frames; const key = this.move + f; if (key === this.drawn) return; const im = sheet(this.move); if (!im.complete || !im.width) return; this.drawn = key;
    const c = m.cols || m.frames; this.g.clearRect(0, 0, this.cv.width, this.cv.height); this.g.drawImage(im, f % c * m.width, Math.floor(f / c) * m.height, m.width, m.height, m.x - this.x, m.y - this.y, m.width, m.height);
  }
}
const otters = $$('canvas[data-pb]').map(cv => { const o = new Otter(cv); cv.otter = o; if (cv.closest('#nav')) o.nav = true; else part(cv, dt => o.tick(dt)); return o; });

// ------------------------------------------------------------ painted water, on the art's own pixel grid
function scene(cv, name, { line = 0, fish = 4, rays = 0, wide = true } = {}) {
  const g = cv.getContext('2d'), im = pic(name), fi = sheet('fish'), F = ATLAS.fish, W0 = cv.width, H = cv.height; let t = 0, hold = 0, W = W0, big = im;
  const school = Array.from({ length: fish }, (_, i) => ({ x: (i * 137 + 40) % W, y: (line || H * .35) + 30 + (i * 47) % 62, v: (i % 2 ? -1 : 1) * (6 + (i * 5) % 8), p: i * 1.7 })), bub = [];
  // On a window a little wider than the painting, its edges are mirrored outwards.
  const widen = () => { const unit = cv.clientHeight / H, want = wide ? Math.max(W0, Math.ceil(vw / unit / 2) * 2) : W0; if (!im.width || (want === W && big !== im)) return; W = cv.width = want; cv.style.width = W * unit + 'px'; if (want === W0) { big = im; return; } const m = (want - W0) / 2; big = Object.assign(document.createElement('canvas'), { width: want, height: H }); const b = big.getContext('2d'); b.drawImage(im, m, 0); b.save(); b.translate(m, 0); b.scale(-1, 1); b.drawImage(im, 0, 0); b.restore(); b.save(); b.translate(m + W0, 0); b.scale(-1, 1); b.drawImage(im, -W0, 0); b.restore(); }; im.addEventListener('load', widen);
  const me = part(cv, dt => {
    if (!im.complete || !im.width) return; t += still ? 0 : dt; hold += dt; if (hold < 1 / 24 && hold !== dt) return; const step = hold; hold = 0;
    g.drawImage(big, 0, 0);
    if (line) for (let r = line - 24; r < line + 5; r++) { const d = (r - line + 24) / 29, s = Math.round(Math.sin(t * (1 + d * .5) + r * .55) * (.6 + d * 1.5)); if (s) g.drawImage(big, 0, r, W, 1, s, r, W, 1); }
    if (rays) for (let i = 0; i < 5; i++) { g.globalAlpha = .03 + .03 * Math.sin(t * .5 + i * 1.9); g.fillStyle = '#e8f6e6'; const x = W * (.34 + i * .075); g.beginPath(); g.moveTo(x, 0); g.lineTo(x + 18, 0); g.lineTo(x + 18 + (i - 2) * 34 + 24, H * .72); g.lineTo(x + (i - 2) * 34 - 8, H * .72); g.fill(); } g.globalAlpha = 1;
    for (const f of school) { f.x += f.v * step; if (f.x > W + 20) f.x = -20; if (f.x < -20) f.x = W + 20; const k = Math.floor(t * F.fps + f.p) % F.frames; g.save(); g.translate(Math.round(f.x), Math.round(f.y + Math.sin(t * 1.1 + f.p) * 4)); if (f.v < 0) g.scale(-1, 1); if (fi.width) g.drawImage(fi, k * F.width, 0, F.width, F.height, -F.width >> 1, -F.height >> 1, F.width, F.height); g.restore(); }
    if (!still && Math.random() < step * 1.3) bub.push({ x: W * (.15 + Math.random() * .7), y: H - 18, p: Math.random() * 6, s: Math.random() < .3 ? 2 : 1 });
    g.fillStyle = 'rgba(226,240,230,.55)'; for (let i = bub.length; i--;) { const b = bub[i]; b.y -= (14 + b.s * 5) * step; b.y < (line || 12) + 5 ? bub.splice(i, 1) : g.fillRect(Math.round(b.x + Math.sin(t * 2 + b.p) * 2), Math.round(b.y), b.s, b.s); }
  }); me.fit = widen; return me;
}
scene($('.cove'), 'cove_clear', { line: 155, fish: 5 }); scene($('.floor'), 'sea_floor', { fish: 4 });
const desk = $('.desk'); scene($('.forest-art'), 'forest', { fish: 5, rays: 1, wide: false });

// ------------------------------------------------------------ hero
const h1 = $('.hero h1'); part($('.hero'), () => { if (!still) h1.style.transform = `translateY(${(y * .24).toFixed(1)}px)`; });

// ------------------------------------------------------------ four sizes open one after another
const states = $('.states'); $$('.edge', states).forEach((e, i) => e.style.setProperty('--i', i));
const seen = new IntersectionObserver(es => es.forEach(e => e.isIntersecting && (e.target.classList.add('in'), seen.unobserve(e.target))), { threshold: .3 }); seen.observe(states);

// ------------------------------------------------------------ music: any source, one island
const now = $('.now'), N = {}; for (const k of ['src', 'h3', 'by', 'tm', 'trk i', 'spin', 'lab', 'wave', 'pl', 'bk', 'fw']) N[k] = $(/^(h3|trk)/.test(k) ? (k === 'h3' ? 'h3' : '.trk i') : '.' + k, now);
const SRC = {
  spotify: { name: 'Spotify', cover: 'cover-low', title: 'Low Tide', by: 'Morrow Bay', at: 102, len: 238, words: ['Let the slow water hold you', 'Morning will find us'], tint: '#8fc4b4', on: true },
  ytm: { name: 'YouTube Music', cover: 'cover-night', title: 'Harbour Lights', by: 'The Tidewalkers', at: 64, len: 201, words: ['Count the lanterns home', 'One for every wave'], tint: '#5f9ec9' },
  tab: { name: 'YouTube, in your browser', cover: 'cover-tab', title: 'Kelp forest, live camera', by: 'Bay Aquarium', wide: true, live: true, words: ['Live streams have no end, so Kelp hides the bar'], tint: '#58b79a' },
  pod: { name: 'Podcasts', cover: 'cover-pod', title: 'Why otters hold hands', by: 'Small Wonders, episode 12', at: 1290, len: 2712, jump: true, words: ['Podcasts get 10 back and 30 on'], tint: '#d9c48a' },
};
const ms = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`; let cur = SRC.spotify, playing = true, loud = false, flip = 0;
function show(id) {
  cur = SRC[id]; const c = `art/${cur.cover}.png`, covers = $$('.cov img', now), ambs = $$('.amb', now); flip ^= 1;
  covers[flip].src = c; covers.forEach((e, i) => e.classList.toggle('on', i === flip)); ambs[flip].style.backgroundImage = `url(${c})`; ambs.forEach((e, i) => e.classList.toggle('on', i === flip)); N.lab.src = c;
  N.src.innerHTML = ICON[id] + cur.name + (cur.live ? '<span class="live">Live</span>' : ''); N.h3.textContent = cur.title; N.by.textContent = cur.by; now.classList.toggle('wide', !!cur.wide);
  N.bk.innerHTML = cur.jump ? ICON.m10 : ICON.back; N.fw.innerHTML = cur.jump ? ICON.p30 : ICON.next; const p = $$('.side p', now); p[0].textContent = cur.words[0]; p[1].textContent = cur.words[1] || '';
  N.tm.style.visibility = N['trk i'].parentElement.style.visibility = cur.live ? 'hidden' : ''; $$('.from button').forEach(b => { b.classList.toggle('on', b.dataset.src === id); b.setAttribute('aria-pressed', b.dataset.src === id); });
}
$$('.from button').forEach(b => b.onclick = () => { picked = true; show(b.dataset.src); }); let picked = false, turn = 0;
N.pl.onclick = () => { loud = !loud; playing = loud || !playing || true; loud ? Sound.play() : Sound.pause(); playing = loud; now.classList.toggle('play', playing); };
N.bk.onclick = () => { cur.at = cur.jump ? Math.max(0, cur.at - 10) : 0; }; N.fw.onclick = () => { if (cur.jump) return cur.at = Math.min(cur.len, cur.at + 30); const k = Object.keys(SRC); picked = true; show(k[(k.indexOf(Object.keys(SRC).find(i => SRC[i] === cur)) + 1) % 2]); };
show('spotify');

const level = new Float32Array(32); let ang = 0, speed = 1, text = '';
const wg = N.wave.getContext('2d'); let ks = [], kg = $('.kelps').getContext('2d');
function kelpBed(b) { // plants rooted along the bottom corners, tallest at the edges
  const cv = $('.kelps'), w = Math.ceil(b.width / PX), h = Math.ceil(b.height / PX); cv.width = w; cv.height = h; cv.style.width = w * PX + 'px'; cv.style.height = h * PX + 'px'; ks = [];
  const put = (n, x, d) => ks.push({ im: sheet('kelp_' + n), a: ATLAS['kelp_' + n], x, d, p: x * .07 }); put('b', -14, 8); put('a', 2, -4); if (w > 380) { put('c', w - 30, 14); put('a', w - 14, 26); }
}
const music = part(desk, (dt, t) => {
  const v = Sound.bands(32, t, playing); for (let i = 0; i < 32; i++) level[i] += (v[i] - level[i]) * Math.min(1, dt * (v[i] > level[i] ? 22 : 7));
  const low = (level[1] + level[2] + level[3] + level[4]) / 4;
  speed += ((playing && !still ? 1 : 0) - speed) * Math.min(1, dt * 3); ang = (ang + dt * speed * 200) % 360; N.spin.style.transform = N.lab.style.transform = `rotate(${ang.toFixed(2)}deg)`;
  if (playing && cur.len) { cur.at = (cur.at + dt) % cur.len; N['trk i'].style.transform = `scaleX(${(cur.at / cur.len).toFixed(4)})`; const s = ms(cur.at) + '|' + ms(cur.len); if (s !== text) { text = s; const [a, z] = $$('span', N.tm); a.textContent = ms(cur.at); z.textContent = ms(cur.len); } }
  // The tide: two smooth swells in the cover's own colour
  const W = 680, H = 92, r = 2; if (N.wave.width !== W * r) { N.wave.width = W * r; N.wave.height = H * r; } wg.setTransform(r, 0, 0, r, 0, 0); wg.clearRect(0, 0, W, H);
  for (let l = 0; l < 2; l++) { const n = 12, pt = i => { const k = l ? n - i : i, e = level[clamp(2 + k * 2, 0, 31)]; return H - 10 - e * (l ? 44 : 64) - Math.sin(t * (l ? .9 : 1.3) + i * .8) * 4; }; wg.beginPath(); wg.moveTo(0, H); wg.lineTo(0, pt(0)); for (let i = 0; i < n; i++) { const x0 = i * W / n, x1 = (i + 1) * W / n, m = (x0 + x1) / 2; wg.bezierCurveTo(m, pt(i), m, pt(i + 1), x1, pt(i + 1)); } wg.lineTo(W, H); wg.fillStyle = cur.tint; wg.globalAlpha = l ? .2 : .26; wg.fill(); } wg.globalAlpha = 1;
  // Kelp bends row by row, further with the bass
  const cv = kg.canvas; kg.clearRect(0, 0, cv.width, cv.height); for (const k of ks) { if (!k.im.width) continue; const { width: w, height: h } = k.a, amp = still ? 0 : 5 + low * 9; for (let r2 = 0; r2 < h; r2 += 2) { const u = 1 - r2 / h; kg.drawImage(k.im, 0, r2, w, 2, Math.round(k.x + Math.sin(t * .85 + k.p - u * 1.6) * amp * u * u), cv.height - h + k.d + r2, w, 2); } }
  if (!picked && !loud && !still && (turn += dt) > 5.5) { turn = 0; const k = Object.keys(SRC); show(k[(k.findIndex(i => SRC[i] === cur) + 1) % 4]); }
}); music.fit = kelpBed;

// ------------------------------------------------------------ pouch: a hand drops the file in, or you do
const drop = $('.drop'), hand = $('.hand'), mouth = $('.tray .isl'), row = $('.tray .row'); let held = null, used = false, busy = false, rest = 0;
const at = { x: 0, y: 0, r: -4, s: 1 }, put = () => { drop.style.transform = `translate(${at.x}px,${at.y}px) rotate(${at.r}deg) scale(${at.s})`; }; put();
async function swallow() {
  busy = true; const z = { duration: 340, easing: 'cubic-bezier(.5,0,.8,.4)', fill: 'forwards' }; await drop.animate([{}, { transform: `translate(${at.x * .6 - 40}px,-190px) rotate(0) scale(.3)`, opacity: 0 }], z).finished;
  mouth.animate([{ transform: 'none' }, { transform: 'scale(.985,1.05)' }, { transform: 'none' }], { duration: 520, easing: 'cubic-bezier(.3,1.5,.5,1)' });
  const tile = $('.ft', drop).cloneNode(true), old = [...row.children].map(e => [e, e.offsetLeft]); const twin = [...row.children].find(e => e.textContent === tile.textContent); row.prepend(tile); (twin || row.lastElementChild).remove(); old.forEach(([e, x]) => e.isConnected && e.animate([{ transform: `translateX(${x - e.offsetLeft}px)` }, { transform: 'none' }], { duration: 560, easing: 'cubic-bezier(.16,1,.3,1)' })); tile.animate([{ transform: 'scale(.4)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 480, easing: 'cubic-bezier(.3,1.4,.5,1)' });
  await new Promise(r => setTimeout(r, 1500)); Object.assign(at, { x: 0, y: 0, r: -4, s: 1 }); drop.getAnimations().forEach(a => a.cancel()); put(); drop.animate([{ opacity: 0, transform: 'translateY(60px) rotate(-4deg)' }, {}], { duration: 600, easing: 'cubic-bezier(.16,1,.3,1)' }); busy = false; rest = 0;
}
drop.onpointerdown = e => { if (busy) return; used = true; hand.style.opacity = 0; const z = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--z')) || 1; held = { x: e.clientX / z - at.x, y: e.clientY / z - at.y, z, px: e.clientX }; drop.setPointerCapture(e.pointerId); at.s = 1.05; put(); };
drop.onpointermove = e => { if (!held) return; at.x = e.clientX / held.z - held.x; at.y = e.clientY / held.z - held.y; at.r = mix(at.r, clamp((e.clientX - held.px) * .9, -14, 14), .3); held.px = e.clientX; put(); };
drop.onpointerup = drop.onpointercancel = () => { if (!held) return; held = null; if (at.y < -70) return void swallow(); const from = drop.style.transform; Object.assign(at, { x: 0, y: 0, r: -4, s: 1 }); put(); drop.animate([{ transform: from }, { transform: drop.style.transform }], { duration: 600, easing: 'cubic-bezier(.2,1.3,.4,1)' }); };
drop.onkeydown = e => { if ((e.key === 'Enter' || e.key === ' ') && !busy) { e.preventDefault(); used = true; hand.style.opacity = 0; swallow(); } };
part($('.tray'), dt => { // the demo, until somebody takes over
  if (used || busy || still) return; rest += dt; const u = clamp((rest - .9) / 1.15), e = u < .5 ? 4 * u ** 3 : 1 - (2 - 2 * u) ** 3 / 2, inn = clamp(rest / .8), q = 1 - (1 - inn) ** 3; hand.style.transform = `translate(${mix(70, 0, q) + e * -30}px,${mix(60, 0, q) - e * 118}px) scale(${rest > .8 ? .92 : 1})`; hand.style.opacity = u >= 1 ? 0 : 1;
  at.x = e * -30; at.y = e * -118; at.r = mix(-4, 2, e); at.s = rest > .8 ? 1.04 : 1; put(); if (u >= 1) { swallow(); }
});

// ------------------------------------------------------------ agents
const ask = $('.ask'), dot = $('#nav em'), navq = $('#navq'), friend = $('.stand canvas').otter;
ask.addEventListener('click', e => {
  const b = e.target.closest('.btn'); if (b) { e.preventDefault(); const yes = /Allow/.test(b.textContent); $('.res b').textContent = yes ? 'Migration finished' : 'Claude stopped there'; $('.res span').textContent = yes ? '4 tables changed on staging. Claude is carrying on.' : 'Nothing was run. It is waiting for your next message.'; ask.classList.add('done'); navq.textContent = yes ? 'Claude is done' : 'Claude stopped'; dot.classList.toggle('ok', yes); if (yes) friend.hop(2); fitNav(); }
  if (e.target.closest('.res button')) { ask.classList.remove('done'); navq.textContent = 'Claude needs an answer'; dot.classList.remove('ok'); fitNav(); }
}); $$('a[href="#"]').forEach(a => { a.removeAttribute('href'); a.setAttribute('role', 'button'); a.tabIndex = 0; a.style.cursor = 'pointer'; a.onkeydown = e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); a.click(); } }; });

// ------------------------------------------------------------ time: scrolling runs the timer, and Pebble rides the line
const water = $('.water'), inner = $('.water .in'), drift = $('.drift'), clocks = $$('.clock'); let shown = '';
const time = part($('#time'), () => {
  const run = clamp((y - time.top) / Math.max(1, time.h - vh)), l = Math.round(vh * mix(.45, .74, run) * dpr) / dpr; water.style.transform = `translateY(${l}px)`; inner.style.transform = `translateY(${-l}px)`; drift.style.transform = `translateY(${l}px)`;
  const s = ms(1500 * (1 - run * .9)).padStart(5, '0'); if (s !== shown) { shown = s; clocks.forEach(c => c.textContent = s); }
});

// ------------------------------------------------------------ the page's own island
const nav = $('#nav'); let mode = 'links'; const fitNav = () => { nav.style.width = $(`.n[data-n=${mode}]`, nav).offsetWidth + 'px'; }; let over = false; nav.onpointerenter = nav.onfocusin = () => { over = true; }; nav.onpointerleave = nav.onfocusout = () => { over = false; };
const marks = [[music, 'music'], [part($('#agents'), () => {}), 'agents'], [time, 'time']], bars = $$('#nav .bars i');
function steer() { const m = y + vh * .42; let to = 'links'; if (!over) for (const [p, n] of marks) if (m > p.top && m < p.top + p.h) to = n; if (to !== mode) { mode = to; $$('.n', nav).forEach(n => n.classList.toggle('on', n.dataset.n === mode)); fitNav(); } }

// ------------------------------------------------------------ one loop
let last = 0; const heads = otters.filter(o => o.nav);
function frame(now) {
  requestAnimationFrame(frame); lenis?.raf(now); const dt = Math.min(.05, (now - last) / 1000 || .016), t = still ? 0 : now / 1000; last = now; if (document.hidden) return;
  for (const p of parts) { p.on = p.top < y + vh + 120 && p.top + p.h > y - 120; if (p.on) p.tick(dt, t); }
  steer(); heads.forEach(o => o.cv.closest('.n').classList.contains('on') && o.tick(dt)); if (mode === 'music') bars.forEach((b, i) => { b.style.transform = `scaleY(${(.2 + clamp(level[2 + i * 5] * 1.5) * .8).toFixed(3)})`; });
}
measure(); fitNav(); document.fonts.ready.then(() => { measure(); fitNav(); }); addEventListener('load', measure); requestAnimationFrame(frame);
