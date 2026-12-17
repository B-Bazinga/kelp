// What keeps this page smooth:
// 1. One loop. A part is only ticked while it is on screen.
// 2. Positions are measured on load and resize, never while scrolling.
// 3. Scrolling changes `transform` and canvases. React draws a section once and then stays out of the way.
import Lenis from 'lenis';
import { useEffect, useRef, type RefObject } from 'react';

export const clamp = (x: number, a = 0, b = 1) => Math.max(a, Math.min(b, x));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
export const smooth = (t: number) => t * t * (3 - 2 * t);
export const view = { y: 0, w: 1280, h: 800, px: 3, dpr: 1, still: false };
export type Part = { el: HTMLElement; tick: (dt: number, t: number) => void; fit?: (b: DOMRect) => void; top: number; h: number; on: boolean; pinned?: boolean };
const parts = new Set<Part>(); let lenis: Lenis | null = null, started = false, due = 0;

/** A pixel of the paintings is a whole number of screen pixels. `--px` is two of them, and `--op` is two of Pebble's, who is drawn a little smaller. */
function unit() { const d = devicePixelRatio || 1, w = document.documentElement.clientWidth; view.dpr = d; view.w = w; view.h = innerHeight; view.px = (Math.max(Math.round(0.85 * d), Math.round((w * d) / 960), 1) * 2) / d; const r = document.documentElement.style; r.setProperty('--px', view.px + 'px'); r.setProperty('--op', (view.px * 0.75).toFixed(3) + 'px'); r.setProperty('--z', Math.min(w > 1500 ? 1.12 : 1, (w - 40) / 708).toFixed(3)); }
function measure(p: Part) { const b = p.el.getBoundingClientRect(); p.top = b.top + scrollY; p.h = b.height; p.pinned = getComputedStyle(p.el).position === 'fixed'; p.fit?.(b); }
export function measureAll() { unit(); parts.forEach(measure); }
const again = () => { clearTimeout(due); due = window.setTimeout(measureAll, 90); };

export function start() {
  if (started) return; started = true; view.still = matchMedia('(prefers-reduced-motion: reduce)').matches; view.y = scrollY; measureAll();
  if (!view.still) { lenis = new Lenis({ lerp: 0.11, wheelMultiplier: 0.85, anchors: { duration: 1.3, easing: (t: number) => 1 - (1 - t) ** 4 } }); }
  addEventListener('scroll', () => { view.y = scrollY; }, { passive: true }); addEventListener('resize', again); new ResizeObserver(again).observe(document.body); document.fonts?.ready.then(measureAll);
  let last = 0; const frame = (now: number) => { requestAnimationFrame(frame); lenis?.raf(now); const dt = Math.min(0.05, (now - last) / 1000 || 0.016); last = now; if (document.hidden) return; const t = view.still ? 0 : now / 1000; for (const p of parts) { p.on = p.pinned || p.top < view.y + view.h + 160 && p.top + p.h > view.y - 160; if (p.on) p.tick(dt, t); } }; requestAnimationFrame(frame);
}
export const scrollTo = (y: number) => lenis ? lenis.scrollTo(y, { duration: 1.1 }) : scrollTo_(y); const scrollTo_ = (y: number) => window.scrollTo({ top: y });

/** Runs `tick` for an element while it is on screen. React empties the ref a moment before it ends the effect, so the ref is asked each time. */
export function useTick(ref: RefObject<HTMLElement | null>, tick: Part['tick'], fit?: Part['fit']) {
  const fns = useRef({ tick, fit }); fns.current = { tick, fit };
  useEffect(() => { start(); const el = ref.current; if (!el) return; const p: Part = { el, tick: (a, b) => { if (ref.current) fns.current.tick(a, b); }, fit: b => { if (ref.current) fns.current.fit?.(b); }, top: 0, h: 0, on: false }; parts.add(p); measure(p); return () => { parts.delete(p); }; }, [ref]);
}

// ---------------------------------------------------------------- pictures
const urls = import.meta.glob('./art/*.{png,webp}', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;
export const art = (name: string) => urls[`./art/${name}.png`] ?? urls[`./art/${name}.webp`];
const pics = new Map<string, HTMLImageElement>();
/** Loads a picture once. It counts as ready only when it is decoded, so nothing pops in half drawn. */
export function pic(name: string) { let i = pics.get(name); if (!i) { i = new Image(); i.decoding = 'async'; i.src = art(name); pics.set(name, i); } return i; }
export const ready = (i: HTMLImageElement) => i.complete && i.naturalWidth > 0;
export const loaded = (...names: string[]) => Promise.all(names.map(n => pic(n).decode().catch(() => {})));

/** Fetches the rest of the pictures while nobody is waiting, so each part of the page is complete when you reach it. */
export const warm = async (names: string[]) => { for (const n of names) await loaded(n); };

/** A spring like the ones in the app. */
export class Spring { v = 0; constructor(public x: number, public k = 260, public z = 0.82, public to = x) {} step(dt: number) { const n = Math.max(1, Math.ceil(dt / 0.008)), h = dt / n; for (let i = 0; i < n; i++) { this.v += ((this.to - this.x) * this.k - this.v * 2 * this.z * Math.sqrt(this.k)) * h; this.x += this.v * h; } if (Math.abs(this.v) < 0.01 && Math.abs(this.to - this.x) < 0.01) { this.x = this.to; this.v = 0; } return this.x; } get still() { return this.x === this.to && this.v === 0; } }
