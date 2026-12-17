import { useRef } from 'react';
import { mix, useTick, view } from './engine';
import { Otter } from './Otter';

/** Pebble swims from the cove to the next part of the page: a little by itself, and further as you scroll. */
export function Swim() {
  const root = useRef<HTMLDivElement>(null), who = useRef<HTMLDivElement>(null), me = useRef({ top: 0, t: 0, x: -1 });
  useTick(root, dt => {
    const m = me.current, seen = (view.y + view.h - m.top) / view.h; m.t += view.still ? 0 : dt; const want = mix(-0.1, 0.95, view.still ? 0.5 : seen) + Math.sin(m.t * 0.35) * 0.03; m.x += (want - m.x) * Math.min(1, dt * 3);
    who.current!.style.transform = `translate(${(m.x * view.w).toFixed(1)}px,${(Math.sin(m.t * 1.3) * 5).toFixed(1)}px)`;
  }, b => { me.current.top = b.top + scrollY; });
  return <div className="lap" ref={root} aria-hidden="true"><div ref={who}><Otter move="swim" /></div></div>;
}
