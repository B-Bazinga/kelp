import { useEffect, useMemo, useRef, type CSSProperties } from 'react';
import ATLAS from './art/atlas.json';
import { pic, ready, useTick, view } from './engine';

export type Sheet = { frames: number; w: number; h: number; fps: number; x: number; y: number; mid: number; /** Sheet pixels to one of Pebble's own pixels. */ z: number; cols: number };
export const sheets = ATLAS as Record<string, Sheet>;
type Props = { move: string; /** Played once before `move`. */ first?: string; /** Played every now and then, and on a click. */ then?: string; hops?: boolean; className?: string; style?: CSSProperties; hop?: number };

/**
 * Pebble. The moves share one canvas that keeps its size from the start, so nothing jumps when a sheet arrives.
 * The canvas holds whole copies of every pixel, at least as many as the screen shows, so they stay square and even at any zoom.
 */
export function Otter({ move, first, then, hops, className, style, hop = 0 }: Props) {
  const ref = useRef<HTMLCanvasElement>(null);
  const z = sheets[move].z, box = useMemo(() => { const a = [move, first, then].filter(Boolean).map(n => sheets[n as string]); const x = Math.min(...a.map(m => m.x)), y = Math.min(...a.map(m => m.y)); return { x, y, w: Math.max(...a.map(m => m.x + m.w)) - x, h: Math.max(...a.map(m => m.y + m.h)) - y }; }, [move, first, then]), m0 = sheets[move], copies = useRef(1);
  const s = useRef({ name: first ?? move, main: move, t: 0, wait: 4, drawn: '' }); if (s.current.main !== move) s.current = { name: first ?? move, main: move, t: 0, wait: 4, drawn: '' };
  const jump = (n = 1) => { const c = ref.current; if (!c || view.still) return; if (then) { s.current.name = then; s.current.t = 0; } c.animate([{ translate: '0 0', easing: 'cubic-bezier(.2,.6,.4,1)' }, { translate: `0 ${-9 * view.px}px`, easing: 'cubic-bezier(.5,0,.8,.5)' }, { translate: '0 0' }], { duration: 430, iterations: n }); };
  useEffect(() => { if (hop) jump(2); }, [hop]);
  useTick(ref, dt => {
    const q = s.current, g = ref.current!.getContext('2d')!; if (view.still) q.name = move; else q.t += dt; let m = sheets[q.name], f = Math.floor(q.t * m.fps);
    if (q.name !== move && f >= m.frames) { q.name = move; q.t = 0; q.wait = 6 + Math.random() * 5; m = sheets[move]; f = 0; }
    if (then && !view.still && q.name === move && (q.wait -= dt) < 0 && f % m.frames === 0) { q.name = then; q.t = 0; m = sheets[then]; f = 0; }
    f %= m.frames; const key = q.name + f; if (key === q.drawn) return; const im = pic(q.name); if (!ready(im)) return; q.drawn = key;
    const k = copies.current; g.imageSmoothingEnabled = false; g.clearRect(0, 0, box.w * k, box.h * k); g.drawImage(im, (f % m.cols) * m.w, Math.floor(f / m.cols) * m.h, m.w, m.h, (m.x - box.x) * k, (m.y - box.y) * k, m.w * k, m.h * k);
  }, b => {
    const c = ref.current!, r = (b.width * view.dpr) / box.w, even = Math.abs(r - Math.round(r)) < 0.03; if (!r) return; const k = Math.min(4, Math.max(1, even ? Math.round(r) : Math.ceil(r)));
    c.style.imageRendering = even ? 'pixelated' : 'auto'; if (c.width !== box.w * k) { copies.current = k; c.width = box.w * k; c.height = box.h * k; s.current.drawn = ''; }
  });
  return <canvas ref={ref} aria-hidden="true" className={'otter ' + (hops ? 'hops ' : '') + (className ?? '')} width={box.w} height={box.h} style={{ '--w': box.w / z, '--h': box.h / z, '--c': (m0.x + m0.w / 2 - m0.mid - box.x) / z, ...style } as CSSProperties} onClick={hops ? () => jump() : undefined} />;
}
