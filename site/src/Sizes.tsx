import { useEffect, useRef, useState } from 'react';
import { art, clamp, mix, scrollTo, smooth, useTick, view } from './engine';
import { Icon } from './Icon';
import { Island, PanelTime, type Shape } from './Island';
import { Otter } from './Otter';

const STEPS = [['Resting', 'A sliver with the time. Pebble naps.'], ['One thing on', 'A song, a timer or an agent, in a few words.'], ['Two things on', 'The second one waits beside it.'], ['Open', 'Click it, and everything is there.']];
const SIZE = [[140, 30, 15], [262, 38, 19], [172, 38, 19], [680, 236, 32]];
/** How much scrolling there is, counted in steps, and where on it each size stands still. */
const LONG = 3.5, REST = [0.12, 1.1, 2.1, 3.3];

/** Scrolling opens the island. Each size holds still for a while, and the way from one to the next follows the hand. */
export function Sizes() {
  const root = useRef<HTMLElement>(null), scr = useRef<HTMLDivElement>(null), shape = useRef<Shape>(null), dot = useRef<HTMLDivElement>(null), rail = useRef<HTMLElement>(null), faces = useRef<(HTMLDivElement | null)[]>([]);
  const me = useRef({ top: 0, h: 1, run: -1 }), [on, setOn] = useState(0), [clock, setClock] = useState('9:41');
  useEffect(() => { const f = () => { const d = new Date(); setClock(`${d.getHours()}:${String(d.getMinutes()).padStart(2, '0')}`); }; f(); const i = setInterval(f, 15000); return () => clearInterval(i); }, []);

  useTick(root, () => {
    const run = clamp((view.y - me.current.top) / Math.max(1, me.current.h - view.h)); if (run === me.current.run) return; me.current.run = run; rail.current!.style.transform = `scaleY(${run.toFixed(4)})`;
    const u = run * LONG, a = clamp(Math.floor(u), 0, 2), f = smooth(clamp((u - a - 0.3) / 0.6)), p = a + f, [w, h, r] = SIZE[a].map((v, k) => mix(v, SIZE[a + 1][k], f));
    const soft = Math.sin(f * Math.PI) * (a === 2 ? 12 : 5); shape.current!.set(w + soft, h + soft * 0.35, r);
    faces.current.forEach((e, n) => { if (!e) return; const d = Math.abs(p - n), o = clamp(1 - d * 2.3); e.style.opacity = o.toFixed(3); e.style.visibility = o ? 'visible' : 'hidden'; e.style.transform = `translateX(-50%) scale(${(1 - d * 0.14).toFixed(3)})`; });
    const s = clamp((p - 1.35) / 0.5) * clamp((2.45 - p) / 0.3), d = dot.current!; d.style.transform = `translateX(${(w / 2 + 8 - (1 - s) * 46).toFixed(1)}px) scale(${(0.3 + s * 0.7).toFixed(3)})`; d.style.opacity = s.toFixed(3); setOn(Math.round(p));
  }, b => { me.current = { top: b.top + scrollY, h: b.height, run: -1 }; scr.current!.style.setProperty('--s', (scr.current!.clientWidth / 780).toFixed(3)); });

  const go = (n: number) => scrollTo(me.current.top + (REST[n] / LONG) * (me.current.h - view.h)), face = (n: number) => (e: HTMLDivElement | null) => { faces.current[n] = e; };
  return (
    <section id="sizes" ref={root}><div className="pin"><div className="w split">
      <div className="say"><h2>One shape,<br />four sizes</h2>
        <div className="steps"><span className="rail"><i ref={rail} /></span>{STEPS.map(([a, b], n) => <button key={a} aria-current={n === on ? 'step' : undefined} onClick={() => go(n)}><b>{a}</b><span>{b}</span></button>)}</div>
      </div>
      <div className="screen" ref={scr}>
        <img className="wall" src={art('night_cove')} alt="" />
        <div className="doc" aria-hidden="true"><i /><i /><i /><i /><i /><i /><i /></div>
        <div className="task" aria-hidden="true"><Icon n="folder-fill" s={15} /><Icon n="globe-bold" s={15} /><Icon n="terminal-window-fill" s={15} /></div>
        <div className="edge"><Island w={140} h={30} r={15} shape={shape}>
          <div ref={face(0)} className="f f0"><Otter move="sleep_s" /><span className="num">{clock}</span></div>
          <div ref={face(1)} className="f f1"><span className="cv"><img src={art('cover_road')} alt="" /><Icon n="simple-icons_youtubemusic" s={13} /></span><b>Love Is A Long Road</b><span className="head"><Otter move="dance_s" /></span><span className="bars run"><i /><i /><i /><i /></span></div>
          <div ref={face(2)} className="f f2"><span className="head"><Otter move="wave_s" /></span><b>Focus</b><span className="num">18:20</span><em /></div>
          <div ref={face(3)} className="f f3"><PanelTime /></div>
        </Island><div className="dot" ref={dot}><img src={art('disc')} alt="" /><img className="lab" src={art('cover_road')} alt="" /></div></div>
      </div>
    </div></div></section>
  );
}
