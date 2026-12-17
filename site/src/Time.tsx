import { useRef } from 'react';
import { clamp, mix, useTick, view } from './engine';
import { live } from './live';
import { Otter } from './Otter';

const show = (s: number) => `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
/** Scrolling runs the timer, and Pebble rides the line. */
export function Time() {
  const root = useRef<HTMLElement>(null), water = useRef<HTMLDivElement>(null), inner = useRef<HTMLDivElement>(null), drift = useRef<HTMLDivElement>(null), a = useRef<HTMLDivElement>(null), b = useRef<HTMLDivElement>(null), me = useRef({ top: 0, h: 1 }), was = useRef('');
  useTick(root, () => { const run = clamp((view.y - me.current.top) / Math.max(1, me.current.h - view.h)), l = Math.round(view.h * mix(0.45, 0.74, run) * view.dpr) / view.dpr; live.run = run * 0.9; water.current!.style.transform = `translateY(${l}px)`; inner.current!.style.transform = `translateY(${-l}px)`; drift.current!.style.transform = `translateY(${l}px)`; const s = show(1500 * (1 - run * 0.9)); if (s !== was.current) { was.current = live.left = s; a.current!.textContent = s; b.current!.textContent = s; } }, r => { me.current = { top: r.top + scrollY, h: r.height }; });
  return <section id="time" ref={root}><div className="hold"><h2 className="w">Watch the time go out</h2><div className="dig" ref={a}>25:00</div><div className="water" ref={water}><div className="in" ref={inner}><h2 className="w" aria-hidden="true">Watch the time go out</h2><div className="dig" aria-hidden="true" ref={b}>25:00</div></div></div><div className="drift" ref={drift}><Otter move="float" /></div><div className="foot w"><p className="lead">Start a timer and the water drops as you work. Glance up, and you know how long is left.</p></div></div></section>;
}
