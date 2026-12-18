import { useEffect, useRef, useState } from 'react';
import { SETUP } from './config';
import { clamp, Spring, useTick, view } from './engine';
import { Icon } from './Icon';
import { Island, type Shape } from './Island';
import { live } from './live';
import { Otter } from './Otter';
import { StarButton } from './stars';

/** The parts of the page that have a place on the arc, in the order of the page. */
const STOPS = [['music', 'Music', 'music-notes-fill'], ['pouch', 'Pouch', 'tote-fill'], ['agents', 'Agents', 'terminal-window-fill'], ['time', 'Timers', 'timer-fill'], ['widgets', 'Widgets', 'puzzle-piece-fill']] as const, N = STOPS.length;
// The arc goes round the island's lower right corner: its radius, the angle between two icons, and where it ends.
const R = 55, STEP = 0.84, END = STEP * 2 + 0.06, CY = 26, LEN = 46 + R * END, BAND = `M${R} -46V0A${R} ${R} 0 0 1 ${(R * Math.cos(END)).toFixed(2)} ${(R * Math.sin(END)).toFixed(2)}`;

/**
 * The page's own island. It stays put and readable.
 * When you move into another part of the page, an arc unrolls round its corner and turns to what is next, which pops and says what it is doing.
 * A moment later it rolls back up into the island. Pointing at the island brings it out again.
 */
export function Nav({ docs = 'docs/', home = '' }: { /** The way to the guide. */ docs?: string; /** The way back to the front page. */ home?: string }) {
  const root = useRef<HTMLElement>(null), row = useRef<HTMLDivElement>(null), shape = useRef<Shape>(null), arc = useRef<HTMLElement>(null), band = useRef<SVGPathElement>(null), tag = useRef<HTMLDivElement>(null), beads = useRef<(HTMLAnchorElement | null)[]>([]);
  const bars = useRef<HTMLSpanElement>(null), left = useRef<HTMLElement>(null), spots = useRef<[number, HTMLElement][]>([]);
  const w = useRef(new Spring(0, 320, 0.8)), out = useRef(new Spring(0, 210, 0.82)), turn = useRef(new Spring(0, 150, 0.78)), cur = useRef(-1), wake = useRef({ until: 0, near: false, landed: true, t: 0 }), [on, setOn] = useState(0), [answered, setAnswered] = useState(false), [song, setSong] = useState(live.song);

  useEffect(() => { spots.current = STOPS.map((s, i) => [i, document.getElementById(s[0])!] as [number, HTMLElement]).filter(s => s[1]); }, []);
  useEffect(() => {
    const el = row.current!, o = new ResizeObserver(() => {
      const n = el.offsetWidth, q = w.current; if (!q.x || view.still) { q.x = n; shape.current?.set(n, 52, 26); root.current!.classList.add('on'); } q.to = n;
    });
    o.observe(el); return () => o.disconnect();
  }, []);

  useTick(root, dt => {
    const q = w.current; if (!q.still) { q.step(dt); shape.current?.set(q.x, 52, 26); } if (!spots.current.length) return;
    let m = -1; const mid = view.h * 0.45; for (const [n, el] of spots.current) { const b = el.getBoundingClientRect(); if (b.top < mid && b.bottom > mid) m = n; }
    const s = out.current, a = turn.current;
    const k = wake.current; k.t += dt;
    if (m !== cur.current) { const was = cur.current; cur.current = m; if (m < 0) s.to = 0; else { s.to = 1; k.until = k.t + 2.6; k.landed = false; a.to = m + N * Math.round((a.to - m) / N); if (s.x < 0.02) a.x = a.to + (m < was ? 0.9 : -0.9); if (view.still) a.x = a.to; setOn(m); } }
    else if (m >= 0) {
      const want = k.near || k.t < k.until ? 1 : 0;
      // Rolling up, the dial winds on a little, as if the arc were wound onto a spool in the island.
      if (want && !s.to) { a.to = m + N * Math.round((a.to - m) / N); k.landed = false; } else if (!want && s.to) a.to -= 0.7;
      s.to = want;
    }
    if (view.still) s.x = s.to;
    // It lands: the icon in front pops, and a ring goes out from it.
    if (!k.landed && m >= 0 && Math.abs(a.x - a.to) < 0.04 && s.x > 0.9) { k.landed = true; const b = beads.current[m]; if (b && !view.still) { b.animate([{ scale: 1 }, { scale: 1.32, offset: 0.35 }, { scale: 1 }], { duration: 520, easing: 'cubic-bezier(.3,1.5,.5,1)' }); b.animate([{ boxShadow: '0 0 0 0 rgb(226 174 46/.75)' }, { boxShadow: '0 0 0 16px rgb(226 174 46/0)' }], { duration: 700, easing: 'ease-out' }); } }
    if (live.answered !== answered) setAnswered(live.answered); if (live.song !== song) setSong(live.song);
    if (!s.still) s.step(dt); if (!a.still) a.step(dt); const e = arc.current!, shown = clamp(s.x); e.style.visibility = shown > 0.02 ? 'visible' : 'hidden'; if (shown < 0.02) return;
    e.style.transform = `translate(${(q.x / 2 - 26).toFixed(1)}px,${CY}px)`; band.current!.style.strokeDashoffset = (LEN * (1 - shown)).toFixed(1);
    beads.current.forEach((b, i) => {
      if (!b) return; const d = ((((i - a.x + 1.5) % N) + N) % N) - 1.5, t = d * STEP, near = clamp(1 - Math.abs(d)), seen = clamp((shown * LEN - 46 - t * R) / 3) * clamp((2.5 - d) * 4);
      b.style.transform = `translate(${(Math.cos(t) * R).toFixed(1)}px,${(d < 0 ? t * R : Math.sin(t) * R).toFixed(1)}px) scale(${(seen * (0.9 + near * 0.1)).toFixed(3)})`; b.style.setProperty('--near', near.toFixed(3));
    });
    const near = clamp(1 - Math.abs(a.x - a.to) * 2.2) * clamp(shown * 3 - 2), g = tag.current!; g.style.transform = `translate(${R - 20}px,-20px) scaleX(${(0.3 + near * 0.7).toFixed(3)})`; g.style.opacity = near.toFixed(3);
    if (left.current && left.current.textContent !== live.left) left.current.textContent = live.left;
    if (bars.current) [...bars.current.children].forEach((b, i) => { (b as HTMLElement).style.transform = `scaleY(${(0.25 + clamp(live.level[2 + i * 5] * 1.4) * 0.75).toFixed(2)})`; });
  });

  return (
    <header id="nav" ref={root} onPointerEnter={() => { wake.current.near = true; }} onPointerLeave={() => { const k = wake.current; k.near = false; k.until = k.t + 1.2; }} onFocus={() => { wake.current.near = true; }} onBlur={() => { const k = wake.current; k.near = false; k.until = k.t + 1.2; }}>
      <Island w={480} h={52} r={26} shape={shape}>
        <div ref={row} className="row">
          <a className="brand" href={home + '#top'} aria-label="Kelp, back to the top"><span className="head"><Otter move="idle_s" then="wave_s" /></span>Kelp</a>
          <nav>
            <a className="x" href={home + '#music'}>Music</a><a className="x" href={home + '#pouch'}>Pouch</a><a className="x" href={home + '#agents'}>Agents</a><a className="x" href={home + '#widgets'}>Widgets</a>
            <a href={docs}>Docs</a>
            <StarButton />
          </nav>
          <a className="get" href={SETUP} aria-label="Download for Windows" title="Download for Windows"><Icon n="download-simple-bold" s={18} /></a>
        </div>
      </Island>
      <nav className="arc" ref={arc} aria-label="Where you are">
        <svg aria-hidden="true"><path ref={band} d={BAND} strokeDasharray={LEN} /></svg>
        <div className="tag" ref={tag} aria-hidden="true">
          {on === 0 && <><b>{song}</b><span className="bars" ref={bars}><i /><i /><i /><i /></span></>}
          {on === 1 && <b>Files and copies</b>}
          {on === 2 && <><b>{answered ? 'Claude is carrying on' : 'Claude needs an answer'}</b><em className={answered ? 'ok' : ''} /></>}
          {on === 3 && <b className="num" ref={left}>25:00</b>}
          {on === 4 && <b>Yours to choose</b>}
        </div>
        {STOPS.map(([id, n, i], k) => <a key={id} ref={e => { beads.current[k] = e; }} href={home + '#' + id} aria-label={n} title={n} aria-current={k === on ? 'true' : undefined}><Icon n={i} s={18} /></a>)}
      </nav>
    </header>
  );
}
