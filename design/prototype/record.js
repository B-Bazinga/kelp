// The record player and its three visualizers. Draws on plain canvas; every size is in CSS pixels.
import { Spring, clamp, mix } from './springs.js';
const TAU = Math.PI * 2, GOLD = '#E2AE2E';

export class Record {
  constructor() {
    this.angle = 0; this.rate = new Spring(0, 'drift'); this.arm = new Spring(0, 'surface');
    this.lift = new Spring(1, 'settle'); this.swap = new Spring(0, 'surface'); this.cover = null; this.press = null; this.held = false;
  }
  // The pressed vinyl (grooves, rim, dead wax) is drawn once per size and reused.
  plate(size, dpr) {
    if (this.press?.size === size && this.press.dpr === dpr) return this.press.c;
    const c = document.createElement('canvas'); c.width = c.height = Math.ceil(size * dpr);
    const g = c.getContext('2d'); g.scale(dpr, dpr); const r = size / 2; g.translate(r, r);
    g.fillStyle = '#0B0F0E'; g.beginPath(); g.arc(0, 0, r - .5, 0, TAU); g.fill();
    if (size > 60) {
      let seed = 7; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
      for (let q = r * .43; q < r * .965; q += 1.15) {
        const gap = [.56, .71, .84].some(b => Math.abs(q / r - b) < .011);
        g.strokeStyle = gap ? 'rgba(0,0,0,.9)' : `rgba(190,215,205,${.045 + rnd() * .09})`; g.lineWidth = gap ? 1.6 : .55;
        g.beginPath(); g.arc(0, 0, q, 0, TAU); g.stroke();
      }
    }
    g.strokeStyle = 'rgba(200,225,215,.28)'; g.lineWidth = .8; g.beginPath(); g.arc(0, 0, r - .8, 0, TAU); g.stroke();
    this.press = { size, dpr, c }; return c;
  }
  step(dt, playing) {
    if (!this.held) { this.rate.aim(playing ? 1 : 0); this.rate.step(dt); this.angle += this.rate.x * dt * 200 * Math.PI / 180; }
    this.arm.step(dt); this.lift.aim(playing ? 0 : 1).step(dt); this.swap.step(dt);
  }
  draw(g, x, y, size, { arm = 1, level = 0, dpr = 2 } = {}) {
    const r = size / 2; g.save(); g.translate(x, y);
    // Quantise the cached size so a growing record does not redraw its grooves on every frame.
    const key = size > 260 ? 560 : size > 60 ? 176 : 48; g.drawImage(this.plate(key, dpr), -r, -r, size, size);
    const lr = r * (size > 60 ? .39 : .62);
    g.save(); g.rotate(this.angle);
    if (this.cover?.complete) { g.beginPath(); g.arc(0, 0, lr, 0, TAU); g.clip(); g.imageSmoothingEnabled = size > 60; const i = this.cover, s = Math.min(i.width, i.height); g.drawImage(i, (i.width - s) / 2, (i.height - s) / 2, s, s, -lr, -lr, lr * 2, lr * 2); }
    g.restore();
    if (size > 60) {
      g.save(); g.rotate(this.angle); g.fillStyle = 'rgba(244,248,241,.5)';
      g.fillRect(r * .46, -.7, r * .1, 1.2); g.restore(); // a scuff, so the spin is easy to see
      g.strokeStyle = 'rgba(7,11,10,.55)'; g.lineWidth = 1.5; g.beginPath(); g.arc(0, 0, lr, 0, TAU); g.stroke();
      // Light stays put while the record turns under it.
      const s = g.createConicGradient(-.9, 0, 0); const a = .13 + level * .1;
      for (const [p, v] of [[0, 0], [.06, a], [.13, 0], [.48, 0], [.56, a * .8], [.64, 0], [1, 0]]) s.addColorStop(p, `rgba(220,232,223,${v})`);
      g.fillStyle = s; g.beginPath(); g.arc(0, 0, r - 1, 0, TAU); g.arc(0, 0, lr + 1, 0, TAU, true); g.fill();
      g.fillStyle = '#070B0A'; g.beginPath(); g.arc(0, 0, 3.2, 0, TAU); g.fill();
      if (arm > .01) this.tonearm(g, r, arm);
    }
    g.restore();
  }
  tonearm(g, r, alpha) {
    const px = r * 1.04, py = -r * .78, len = r * 1.28, up = this.lift.x;
    // Resting beside the record, then from the first groove towards the label as the song plays.
    const a = mix(mix(1.94, 2.28, clamp(this.arm.x)), 1.66, clamp(up, -.2, 1.2));
    g.save(); g.globalAlpha = alpha; g.translate(px, py); g.rotate(a);
    g.shadowColor = 'rgba(0,0,0,.6)'; g.shadowBlur = 5 + up * 5; g.shadowOffsetY = 2 + up * 5;
    g.strokeStyle = '#DCE8DF'; g.lineWidth = Math.max(2.6, r * .028); g.lineCap = 'round'; g.beginPath(); g.moveTo(-r * .17, 0); g.lineTo(len * .8, 0); g.lineTo(len * .93, r * .07); g.stroke();
    g.fillStyle = GOLD; g.save(); g.translate(len * .95, r * .085); g.rotate(.4); g.beginPath(); g.roundRect(-r * .04, -r * .055, r * .17, r * .11, 2); g.fill(); g.restore();
    g.shadowColor = 'transparent'; g.fillStyle = '#9DB3A9'; g.beginPath(); g.roundRect(-r * .28, -r * .07, r * .15, r * .14, 3); g.fill();
    g.fillStyle = '#202B28'; g.beginPath(); g.arc(0, 0, r * .11, 0, TAU); g.fill(); g.fillStyle = '#DCE8DF'; g.beginPath(); g.arc(0, 0, r * .05, 0, TAU); g.fill();
    g.restore();
  }
}

// Ring: the sound thrown off the rim of the record.
export function ring(g, x, y, r, b, alpha = 1) {
  const n = 88; g.save(); g.translate(x, y); g.lineCap = 'round'; g.lineWidth = Math.max(1.4, r * .026); g.strokeStyle = GOLD;
  for (let i = 0; i < n; i++) {
    const m = i < n / 2 ? i : n - 1 - i, v = b[Math.floor(m / (n / 2) * b.length)] || 0, a = i / n * TAU + Math.PI / 2;
    const r0 = r * 1.07, r1 = r0 + r * .025 + v * r * .34; g.globalAlpha = alpha * (.35 + v * .65);
    g.beginPath(); g.moveTo(Math.cos(a) * r0, Math.sin(a) * r0); g.lineTo(Math.cos(a) * r1, Math.sin(a) * r1); g.stroke();
  }
  g.restore();
}

// Tide: the whole panel fills, and each band pushes up its stretch of water.
export function tide(g, w, h, b, t, alpha = 1) {
  g.save(); g.globalAlpha = alpha; const lift = b.reduce((a, v) => a + v, 0) / b.length;
  [['#0E4A3B', 26, .7, 0], ['#155B49', 12, 1, 1.9]].forEach(([c, up, gain, ph], k) => {
    g.beginPath(); g.moveTo(-24, h + 8); const top = [];
    for (let x = -24; x <= w + 24; x += 6) {
      const u = clamp(x / w) * (b.length - 1), i = Math.floor(u), f = u - i, s = f * f * (3 - 2 * f), v = mix(b[i], b[Math.min(i + 1, b.length - 1)], s);
      const y = h - up - lift * 26 - v * 62 * gain - Math.sin(x * .018 + t * 1.6 + ph) * 4; top.push([x, y]); g.lineTo(x, y);
    }
    g.lineTo(w + 24, h + 8); g.fillStyle = c; g.fill();
    if (k) { g.beginPath(); top.forEach(([x, y], i) => i ? g.lineTo(x, y) : g.moveTo(x, y)); g.strokeStyle = GOLD; g.lineWidth = 2; g.stroke(); }
  }); g.restore();
}

// Kelp: a blade per band. Loud bands stand tall, quiet ones drift.
const tall = [];
export function kelp(g, w, h, b, t, dt = .016, alpha = 1) {
  g.save(); g.lineCap = 'round';
  for (let i = 0; i < b.length; i++) {
    const s = tall[i] ??= new Spring(0, 'surface'); s.k = 130; s.z = .55; s.aim(b[i]).step(dt);
    const x0 = (i + .5) / b.length * w, clear = clamp((Math.abs(x0 - 360) - 96) / 60), H = 14 + Math.max(0, s.x) * mix(16, 122, clear) + clear * 8, // keeps a clearing under the buttons
       seg = Math.max(3, Math.round(H / 11)); let x = x0, y = h + 2;
    const back = i % 2; g.strokeStyle = back ? '#155B49' : '#8E7220'; g.fillStyle = back ? '#1B6D58' : i % 3 ? GOLD : '#C2952A'; g.lineWidth = 2; g.globalAlpha = alpha * (back ? .85 : 1);
    for (let k = 1; k <= seg; k++) {
      const u = k / seg, nx = x0 + Math.sin(t * 1.5 + i * .8 + u * 2.4) * 8 * u * (1 + s.x), ny = h - H * u;
      g.beginPath(); g.moveTo(x, y); g.lineTo(nx, ny); g.stroke();
      const side = k % 2 ? 1 : -1, a = -Math.PI / 2 + side * (.95 - u * .5) + Math.sin(t * 2 + i + k) * .14, L = 13 * (1.1 - u * .5);
      g.save(); g.translate(nx, ny); g.rotate(a); g.beginPath(); g.ellipse(L / 2, 0, L / 2, 2.5, 0, 0, TAU); g.fill(); g.restore(); x = nx; y = ny;
    }
  } g.restore();
}
