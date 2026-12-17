import { useRef } from 'react';
import { pic, ready, useTick, view } from './engine';
import { sheets } from './Otter';

const W0 = 480, H = 270;
type Bubble = { x: number; y: number; p: number; s: number };
/** A painting whose water moves, on the painting's own grid. On wide windows its edges are mirrored outwards. */
export function Water({ name, line = 0, fish = 4, className }: { name: string; line?: number; fish?: number; className: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const state = useRef({ t: 0, hold: 1, W: W0, big: null as HTMLCanvasElement | null, bub: [] as Bubble[], school: Array.from({ length: fish }, (_, i) => ({ x: (i * 137 + 40) % W0, y: (line || H * 0.35) + 30 + ((i * 47) % 62), v: (i % 2 ? -1 : 1) * (6 + ((i * 5) % 8)), p: i * 1.7 })) });

  const widen = () => {
    const im = pic(name), c = ref.current, q = state.current; if (!c || !ready(im)) return false;
    const want = Math.max(W0, Math.ceil(view.w / (c.clientHeight / H) / 2) * 2); if (q.big && q.W === want) return true;
    q.W = c.width = want; c.style.width = (want * c.clientHeight) / H + 'px'; q.big = Object.assign(document.createElement('canvas'), { width: want, height: H });
    const b = q.big.getContext('2d')!, m = (want - W0) / 2; b.drawImage(im, m, 0); b.save(); b.translate(m, 0); b.scale(-1, 1); b.drawImage(im, 0, 0); b.restore(); b.translate(m + W0, 0); b.scale(-1, 1); b.drawImage(im, -W0, 0); return true;
  };

  useTick(ref, dt => {
    const q = state.current; if (!widen()) return; if (!view.still) q.t += dt; q.hold += dt; if (q.hold < 1 / 24) return; const step = Math.min(0.1, q.hold); q.hold = 0;
    const g = ref.current!.getContext('2d')!, { t, W } = q, big = q.big!; g.drawImage(big, 0, 0); ref.current!.classList.add('in');
    if (line) for (let r = line - 24; r < line + 5; r++) { const d = (r - line + 24) / 29, o = Math.round(Math.sin(t * (1 + d * 0.5) + r * 0.55) * (0.6 + d * 1.5)); if (o) g.drawImage(big, 0, r, W, 1, o, r, W, 1); }
    const F = sheets.fish, fi = pic('fish');
    for (const f of q.school) {
      if (!view.still) f.x += f.v * step; if (f.x > W + 20) f.x = -20; if (f.x < -20) f.x = W + 20; if (!ready(fi)) continue;
      g.save(); g.translate(Math.round(f.x), Math.round(f.y + Math.sin(t * 1.1 + f.p) * 4)); if (f.v < 0) g.scale(-1, 1); g.drawImage(fi, (Math.floor(t * F.fps + f.p) % F.frames) * F.w, 0, F.w, F.h, -F.w >> 1, -F.h >> 1, F.w, F.h); g.restore();
    }
    if (!view.still && Math.random() < step * 1.3) q.bub.push({ x: W * (0.15 + Math.random() * 0.7), y: H - 18, p: Math.random() * 6, s: Math.random() < 0.3 ? 2 : 1 });
    q.bub = q.bub.filter(b => (b.y -= (14 + b.s * 5) * step) > (line || 12) + 5); g.fillStyle = 'rgba(226,240,230,.55)'; for (const b of q.bub) g.fillRect(Math.round(b.x + Math.sin(t * 2 + b.p) * 2), Math.round(b.y), b.s, b.s);
  }, () => { widen(); state.current.hold = 1; });
  return <canvas ref={ref} className={className} width={W0} height={H} aria-hidden="true" />;
}
