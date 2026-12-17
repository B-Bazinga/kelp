import { useRef } from 'react';
import { clamp, pic, ready, useTick, view } from './engine';
import { sheets } from './Otter';

const W0 = 960, H = 540;
type Bubble = { x: number; y: number; p: number; s: number };
/** A painting whose water moves, on the painting's own grid. On wide windows its edges are mirrored outwards. `line` is the row the surface is on. */
export function Water({ name, line = 0, fish = 4, className }: { name: string; line?: number; fish?: number; className: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const state = useRef({ t: 0, hold: 1, W: 0, k: 1, big: null as HTMLCanvasElement | null, bub: [] as Bubble[], school: Array.from({ length: fish }, (_, i) => ({ x: (i * 274 + 80) % W0, y: (line || H * 0.35) + 60 + ((i * 94) % 124), v: (i % 2 ? -1 : 1) * (12 + ((i * 10) % 16)), p: i * 1.7 })) });

  const widen = () => {
    const im = pic(name), c = ref.current, q = state.current; if (!c || !ready(im)) return false;
    // Whole copies of every pixel. Where the screen has room for one and a half, it gets two, scaled down evenly.
    const r = (c.clientHeight * view.dpr) / H, even = Math.abs(r - Math.round(r)) < 0.03, k = Math.max(1, even ? Math.round(r) : Math.ceil(r)), want = Math.max(W0, Math.ceil(view.w / (c.clientHeight / H) / 4) * 4); if (q.big && q.W === want && q.k === k) return true;
    q.W = want; q.k = k; c.width = want * k; c.height = H * k; c.style.width = (want * c.clientHeight) / H + 'px'; c.style.imageRendering = even ? 'pixelated' : 'auto'; q.big = Object.assign(document.createElement('canvas'), { width: want, height: H });
    const b = q.big.getContext('2d')!, m = (want - W0) / 2; b.drawImage(im, m, 0); b.save(); b.translate(m, 0); b.scale(-1, 1); b.drawImage(im, 0, 0); b.restore(); b.translate(m + W0, 0); b.scale(-1, 1); b.drawImage(im, -W0, 0); return true;
  };

  useTick(ref, dt => {
    const q = state.current; if (!widen()) return; if (!view.still) q.t += dt; q.hold += dt; if (q.hold < 1 / 24) return; const step = Math.min(0.1, q.hold); q.hold = 0;
    const g = ref.current!.getContext('2d')!, { t, W, k } = q, big = q.big!; g.setTransform(k, 0, 0, k, 0, 0); g.imageSmoothingEnabled = false; g.drawImage(big, 0, 0); ref.current!.classList.add('in');
    if (line) for (let r = line - 48; r < line + 10; r += 2) { const d = (r - line + 48) / 58, o = Math.round(Math.sin(t * (1 + d * 0.5) + r * 0.275) * (1.2 + d * 3)); if (o) g.drawImage(big, 0, r, W, 2, o, r, W, 2); }
    const F = sheets.bigfish, fi = pic('bigfish');
    // Fish fade a little while they pass behind the words in the middle.
    for (const f of q.school) {
      if (!view.still) f.x += f.v * step; if (f.x > W + 40) f.x = -40; if (f.x < -40) f.x = W + 40; if (!ready(fi)) continue;
      g.save(); if (line) g.globalAlpha = 0.22 + 0.78 * clamp((Math.abs(f.x - W / 2) - 190) / 70); g.translate(Math.round(f.x), Math.round(f.y + Math.sin(t * 1.1 + f.p) * 8)); if (f.v < 0) g.scale(-1, 1); g.drawImage(fi, (Math.floor(t * F.fps + f.p) % F.frames) * F.w, 0, F.w, F.h, -F.w >> 1, -F.h >> 1, F.w, F.h); g.restore();
    }
    if (!view.still && Math.random() < step * 1.3) q.bub.push({ x: W * (0.15 + Math.random() * 0.7), y: H - 36, p: Math.random() * 6, s: Math.random() < 0.3 ? 4 : Math.random() < 0.5 ? 3 : 2 });
    q.bub = q.bub.filter(b => (b.y -= (28 + b.s * 5) * step) > (line || 24) + 10); g.fillStyle = 'rgba(226,240,230,.55)'; for (const b of q.bub) g.fillRect(Math.round(b.x + Math.sin(t * 2 + b.p) * 4), Math.round(b.y), b.s, b.s);
  }, () => { widen(); state.current.hold = 1; });
  return <canvas ref={ref} className={className} width={W0} height={H} aria-hidden="true" />;
}
