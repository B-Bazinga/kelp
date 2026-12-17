// The app's four scenes, moved by the sound in the same way. A port of crates/kelp-ui/src/stage.rs.
import { clamp, pic, ready } from './engine';
import { sheets } from './Otter';
export const W = 850, H = 295, SKY = 254, SEA = 253;
export type Theme = 'sunset' | 'aurora' | 'reef' | 'rain';
const BAYER = [0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34];
const SIN = new Float32Array(1024).map((_, i) => Math.sin((i / 1024) * Math.PI * 2)), sin = (x: number) => SIN[Math.floor(x * 162.9747) & 1023];
const pixels = new Map<string, ImageData>();
function read(name: string) { let d = pixels.get(name); if (d) return d; const i = pic(name); if (!ready(i)) return null; const c = document.createElement('canvas'); c.width = i.naturalWidth; c.height = i.naturalHeight; const g = c.getContext('2d', { willReadFrequently: true })!; g.drawImage(i, 0, 0); d = g.getImageData(0, 0, c.width, c.height); pixels.set(name, d); return d; }

export class Stage {
  b = new Float32Array(32); base = new Uint8ClampedArray(0); kind = new Uint8Array(W * H); out = new ImageData(W, H); line = H; ground = new Int16Array(W); beat = 0; drops: { x: number; y: number; v: number; s: number }[] = []; rings: number[][] = [];
  private constructor(public theme: Theme, d: ImageData) { this.base = new Uint8ClampedArray(d.data); for (let i = 0; i < W * H; i++) { this.kind[i] = d.data[i * 4 + 3]; this.base[i * 4 + 3] = 255; } const l = this.kind.indexOf(SEA); this.line = l < 0 ? H : Math.floor(l / W); for (let x = 0; x < W; x++) { let y = H - 1; while (y >= 0 && this.kind[y * W + x] === 255) y--; this.ground[x] = y + 1; } }
  static make(t: Theme) { const d = read('stage_' + t); return d && new Stage(t, d); }
  glow(x: number, y: number, r: number, g: number, b: number, a: number, only: number) { if (x < 0 || y < 0 || x >= W || y >= H) return; const i = y * W + x; if (this.kind[i] !== only) return; const o = this.out.data, j = i * 4; o[j] += (r - o[j]) * a; o[j + 1] += (g - o[j + 1]) * a; o[j + 2] += (b - o[j + 2]) * a; }
  step(b: Float32Array, t: number, dt: number) {
    for (let i = 0; i < 32; i++) this.b[i] += (b[i] - this.b[i]) * (b[i] > this.b[i] ? 0.65 : 0.22); const low = (this.b[0] + this.b[1] + this.b[2] + this.b[3]) / 4, hit = low > this.beat + 0.12; this.beat += (low - this.beat) * 0.2; const o = this.out.data, z = this.base; o.set(z);
    for (let y = this.line + 1; y < H; y++) { const d = (y - this.line) / (H - this.line), s = Math.round(sin(t * (0.9 + d * 0.5) + y * 0.62) * (1 + d * 3.2)); if (!s) continue; const row = y * W; for (let x = 0; x < W; x++) { const f = row + clamp(x - s, 0, W - 1); if (this.kind[row + x] !== SEA || this.kind[f] !== SEA) continue; const a = (row + x) * 4, c = f * 4; o[a] = z[c]; o[a + 1] = z[c + 1]; o[a + 2] = z[c + 2]; } }
    this[this.theme](t, dt, hit);
  }
  /** The light the sun lays on the water is the sound: low notes far out, high ones close by. */
  sunset(t: number) {
    for (let y = this.line + 2; y < H; y++) { const n = y - this.line - 2; if (n % 3 === 2) continue; const v = this.b[Math.min(31, Math.floor((Math.floor(n / 3) * 32) / 24))]; if (v < 0.04) continue; const half = Math.floor(8 + v * 78), o = Math.trunc(sin(t * 1.6 + y * 0.9) * 4), c = v > 0.6 ? [255, 233, 174] : v > 0.3 ? [255, 199, 116] : [246, 146, 88]; for (let x = -half; x <= half; x++) if ((1 - Math.abs(x) / half) * 1.7 > BAYER[(y & 3) * 4 + (x & 3)]) this.glow(684 + o + x, y, c[0], c[1], c[2], 0.8, SEA); }
    for (let i = 0; i < 3; i++) { const x = Math.floor(((t * (9 + i * 1.5) + i * 34 + 120) % 1000) - 60), y = Math.floor(96 + i * 9 + sin(t * 0.7 + i) * 5); for (const [a, b] of sin(t * 5 + i * 2) > 0 ? [[-3, -2], [-2, -1], [-1, 0], [1, 0], [2, -1], [3, -2]] : [[-4, 0], [-3, 0], [-2, -1], [2, -1], [3, 0], [4, 0]]) this.glow(x + a, y + b, 34, 26, 56, 1, SKY); }
  }
  aurora(t: number) {
    for (let x = 0; x < W; x++) for (let l = 0; l < 2; l++) {
      const foot = 146 - l * 30 + sin(x * 0.011 + t * 0.16 + l * 2.1) * 20 + sin(x * 0.027 - t * 0.23 + l) * 9, i = ((x / W) * 22 + l * 4) % 31, f = i % 1, v = this.b[Math.floor(i)] * (1 - f) + this.b[Math.floor(i) + 1] * f, fold = 0.5 + 0.5 * sin(x * 0.09 + sin(x * 0.021 + t * 0.3) * 3 + t * 0.5), soft = 0.5 + 0.5 * sin(x * 0.008 - t * 0.1 + l * 3), tall = (30 + 34 * soft + v * 74) * (0.72 + 0.28 * fold), strong = (0.16 + 0.16 * soft + 0.5 * v) * (0.45 + 0.55 * fold) * (l ? 0.7 : 1);
      for (let y = Math.max(2, Math.floor(foot - tall)); y < Math.floor(foot); y++) { const h = (foot - y) / tall, q = strong * (1 - h) * (1 - h * 0.4) * clamp((foot - y) / 7) * 7, n = (Math.floor(q) + (q % 1 > BAYER[(y & 3) * 4 + (x & 3)] ? 1 : 0)) / 7; if (n <= 0) continue; if (h < 0.45) { const k = h / 0.45; this.glow(x, y, 96 - 36 * k, 240 - 44 * k, 156 + 40 * k, n, SKY); } else { const k = (h - 0.45) / 0.55; this.glow(x, y, 60 + 72 * k, 196 - 104 * k, 196 + 10 * k, n, SKY); } }
      if (!l) { const deep = Math.floor(tall * 0.45); for (let k = 0; k < deep; k++) { const y = this.line + 3 + k; if ((y + Math.floor(t * 2)) % 3 === 0) continue; const a = strong * 0.55 * (1 - k / deep); if (a * 2 > BAYER[(y & 3) * 4 + (x & 3)]) this.glow(x, y, 96, 240, 156, 0.2 + a * 0.3, SEA); } }
    }
  }
  paint(name: string, frame: number, x: number, y: number, flip: boolean, a: number) { const d = read(name), s = sheets[name]; if (!d) return; for (let v = 0; v < s.h; v++) for (let u = 0; u < s.w; u++) { const j = ((Math.floor(frame / s.cols) * s.h + v) * d.width + (frame % s.cols) * s.w + (flip ? s.w - 1 - u : u)) * 4; if (d.data[j + 3] > 127) this.glow(x + u, y + v, d.data[j], d.data[j + 1], d.data[j + 2], a, SKY); } }
  reef(t: number, dt: number, hit: boolean) {
    for (let i = 0; i < 5; i++) { const a0 = 0.05 + 0.04 * sin(t * 0.5 + i * 1.9) + this.b[i * 3] * 0.1, x0 = 70 + i * 168 + sin(t * 0.12 + i) * 16; for (let y = 20; y < 250; y++) { const k = y - 20, q = a0 * clamp(1.15 - k / 230) * clamp(k / 40) * 24; for (let x = Math.floor(x0 + k * 0.42); x < x0 + 24 + k * 0.6; x++) if (q >= 1 || q % 1 > BAYER[(y & 3) * 4 + (x & 3)]) this.glow(x, y, 168, 214, 196, (Math.floor(q) + 1) / 24, SKY); } }
    for (let i = 0; i < 6; i++) { const v = (12 + ((i * 5) % 9)) * (i % 2 ? -1 : 1), x = ((((i * 151 + t * v) % (W + 60)) + W + 60) % (W + 60)) - 30; this.paint('fish', Math.floor(t * 7 + i) % 4, Math.floor(x), Math.floor(172 + ((i * 47) % 74) + sin(t * 1.1 + i * 1.7) * 4), v < 0, 0.9); }
    for (const [x, y, q] of [[318, 196, 0], [560, 150, 2.4]]) this.paint('jelly', Math.floor(t * 3 + q) % 4, Math.floor(x + sin(t * 0.2 + q) * 18), Math.floor(y + sin(t * 0.45 + q) * 9 - this.beat * 10), false, 0.75);
    for (let n = hit ? 4 : Math.random() < dt * 2.4 ? 1 : 0; n--;) if (this.drops.length < 90) this.drops.push({ x: [92, 150, 676, 806][Math.floor(Math.random() * 4)] + Math.random() * 22 - 11, y: 268, v: 24 + Math.random() * 22, s: Math.random() < 0.35 ? 3 : 2 });
    this.drops = this.drops.filter(d => (d.y -= d.v * dt) > 40); for (const d of this.drops) { const x = Math.floor(d.x + sin(t * 2 + d.v) * 2), y = Math.floor(d.y); for (let a = 0; a < d.s; a++) for (let c = 0; c < d.s; c++) this.glow(x + a, y + c, a || c ? 170 : 244, a || c ? 220 : 255, a || c ? 206 : 248, 0.75, SKY); }
  }
  rain(_t: number, dt: number) {
    const want = 150 + Math.floor(this.beat * 170); while (this.drops.length < want) this.drops.push({ x: Math.random() * 900, y: Math.random() * -280, v: 330 + Math.random() * 190, s: 5 + Math.floor(Math.random() * 7) }); const both = (x: number, y: number, r: number, g: number, b: number, a: number) => { this.glow(x, y, r, g, b, a, SKY); this.glow(x, y, r, g, b, a, SEA); };
    this.drops.forEach((d, i) => { d.y += d.v * dt; d.x -= d.v * dt * 0.14; const near = d.v > 440, g = this.ground[clamp(Math.floor(d.x), 0, W - 1)], end = Math.min(g, near ? H : this.line + ((i * 13) % 50)); if (d.y > end) { if (this.rings.length < 60) this.rings.push([d.x, end, 0]); if (this.drops.length > want) d.s = 0; d.x = Math.random() * 950; d.y = -12 - Math.random() * 50; return; } const x = Math.floor(d.x), y = Math.floor(d.y); for (let k = 0; k < d.s; k++) if (y - k > 33) both(x + Math.floor(k / 6), y - k, 150, 178, 196, (near ? 0.42 : 0.22) * clamp((y - k - 34) / 60)); }); this.drops = this.drops.filter(d => d.s > 0);
    this.rings = this.rings.filter(r => (r[2] += dt * 3.4) < 1); for (const [rx, ry, a] of this.rings) { const x = Math.floor(rx), y = Math.floor(ry); if (this.ground[clamp(x, 0, W - 1)] <= y) { const h = Math.floor(a * 5); for (const d of [-1, 1]) both(x + d * (1 + h), y - 3 + Math.abs(h - 2), 178, 200, 214, 0.7 * (1 - a)); } else { const w = 2 + Math.floor(a * 6); for (const d of [-w, w, 1 - w, w - 1]) both(x + d, y, 138, 170, 190, 0.5 * (1 - a)); } }
  }
}
