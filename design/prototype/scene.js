// A living pixel scene: the painted cove, plus water that moves, light that breathes, fish and bubbles.
// Everything happens on the 480 x 270 grid and moves in whole pixels, so it stays true pixel art.
import { Spring, clamp, reduced } from './springs.js';

export class Scene {
  constructor(cv, { src = IMG.cove_clear, alt = src === IMG.cove_clear && IMG.night_cove, line = 155, fish = 5, rays = true } = {}) {
    Object.assign(this, { cv, g: cv.getContext('2d'), line, rays, t: 0, look: 0, px: 0, py: 0, day: Object.assign(new Image(), { src }), dark: alt && Object.assign(new Image(), { src: alt }), night: new Spring(0, 'drift') });
    this.bg = Object.assign(document.createElement('canvas'), { width: 480, height: 270 }); this.mix = this.bg.getContext('2d'); this.glow = Array.from({ length: 26 }, (_, i) => ({ x: 24 + (i * 73) % 432, y: line + 18 + (i * 37) % 84, p: i * 2.1 }));
    this.g.imageSmoothingEnabled = false; this.bub = [];
    this.fish = Array.from({ length: ATLAS.fish ? fish : 0 }, (_, i) => ({ x: (i * 137) % 480, y: line + 24 + (i * 47) % 70, v: (i % 2 ? -1 : 1) * (7 + (i * 5) % 9), p: i * 1.7 }));
    this.sheet = ATLAS.fish && Object.assign(new Image(), { src: IMG.fish });
  }
  // Day and night share one composition, so crossfading them makes night fall.
  draw(dt) {
    if (!this.day.complete) return; const n = clamp(this.night.step(dt)), m = this.mix; m.globalAlpha = 1; m.drawImage(this.day, 0, 0); if (n && this.dark.complete) { m.globalAlpha = n; m.drawImage(this.dark, 0, 0); } this.t += reduced() ? 0 : dt; const { g, t, line } = this, W = this.cv.width, H = this.cv.height;
    g.globalAlpha = 1; g.drawImage(this.bg, 0, 0);
    // Surface band: rows slide sideways by whole pixels, more towards the viewer.
    for (let y = line - 26; y < line + 5; y++) { const d = (y - line + 26) / 31, s = Math.round(Math.sin(t * (1 + d * .5) + y * .55) * (1 + d * 1.8)); if (s) g.drawImage(this.bg, 0, y, W, 1, s, y, W, 1); if (s) g.drawImage(this.bg, s > 0 ? 0 : W - 4, y, 4, 1, s > 0 ? 0 : W - 4, y, 4, 1); }
    // Kelp: columns below the surface sway, the edges more than the middle.
    for (let y = line + 6; y < H - 12; y += 2) { const d = 1 - (y - line) / (H - line), s = Math.round(Math.sin(t * .8 + y * .045) * 2.4 * d); if (s) { g.drawImage(this.bg, 0, y, 150, 2, s, y, 150, 2); g.drawImage(this.bg, 330, y, 150, 2, 330 - s, y, 150, 2); } }
    if (this.rays) for (let i = 0; i < 4; i++) { g.globalAlpha = .035 + .035 * Math.sin(t * .6 + i * 1.9); g.fillStyle = '#DCE8DF'; const x = 130 + i * 62; g.beginPath(); g.moveTo(x, line + 2); g.lineTo(x + 20, line + 2); g.lineTo(x + 66, line + 92); g.lineTo(x + 34, line + 92); g.fill(); }
    g.globalAlpha = 1;
    for (const f of this.fish) { f.x += f.v * dt; if (f.x > W + 20) f.x = -20; if (f.x < -20) f.x = W + 20; const a = ATLAS.fish, k = Math.floor(t * a.fps + f.p) % a.frames, y = f.y + Math.sin(t * 1.1 + f.p) * 4; g.save(); g.translate(Math.round(f.x), Math.round(y)); if (f.v < 0) g.scale(-1, 1); g.drawImage(this.sheet, k * a.width, 0, a.width, a.height, -a.width >> 1, -a.height >> 1, a.width, a.height); g.restore(); }
    if (n > .05) for (const s of this.glow) { g.globalAlpha = n * clamp(Math.sin(t * .9 + s.p) * 1.2); g.fillStyle = '#7FD6A8'; g.fillRect(Math.round(s.x + Math.sin(t * .4 + s.p) * 5), Math.round(s.y + Math.cos(t * .3 + s.p) * 4), 1, 1); } g.globalAlpha = 1;
    if (Math.random() < dt * 1.6) this.bub.push({ x: 60 + Math.random() * 360, y: H - 20, p: Math.random() * 6, s: Math.random() < .3 ? 2 : 1 });
    g.fillStyle = 'rgba(220,232,223,.6)'; for (let i = this.bub.length; i--;) { const b = this.bub[i]; b.y -= (13 + b.s * 5) * dt; if (b.y < line + 4) this.bub.splice(i, 1); else g.fillRect(Math.round(b.x + Math.sin(t * 2 + b.p) * 2), Math.round(b.y), b.s, b.s); }
  }
}
