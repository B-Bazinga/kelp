import { useEffect, useRef, useState } from 'react';
import { GITHUB, REPO, SETUP } from './config';
import { art, clamp, Spring, useTick, view } from './engine';
import { Icon } from './Icon';
import { Island, type Shape } from './Island';
import { live } from './live';
import { Otter } from './Otter';

/** Asked once per visit. Until the repository is public there is no number, and the link stands by itself. */
export function useStars() {
  const [n, set] = useState<number | null>(null);
  useEffect(() => {
    const had = sessionStorage.getItem('stars'); if (had) return set(+had);
    fetch(`https://api.github.com/repos/${REPO}`).then(r => (r.ok ? r.json() : null)).then(j => {
      if (typeof j?.stargazers_count === 'number') { sessionStorage.setItem('stars', String(j.stargazers_count)); set(j.stargazers_count); }
    }).catch(() => {});
  }, []);
  return n;
}
export const short = (n: number) => (n < 1000 ? String(n) : (n / 1000).toFixed(n < 10000 ? 1 : 0).replace('.0', '') + 'k');

type Mode = '' | 'music' | 'agents' | 'time';
/** The page's own island. It stays put and readable; what a section is doing waits beside it, as in the app. */
export function Nav({ docs = false }: { docs?: boolean }) {
  const home = docs ? '../' : '', stars = useStars();
  const root = useRef<HTMLElement>(null), row = useRef<HTMLDivElement>(null), shape = useRef<Shape>(null), side = useRef<HTMLDivElement>(null);
  const bars = useRef<HTMLSpanElement>(null), ring = useRef<SVGCircleElement>(null), disc = useRef<HTMLImageElement>(null), spots = useRef<[Mode, HTMLElement][]>([]);
  const w = useRef(new Spring(0, 320, 0.8)), out = useRef(new Spring(0, 300, 0.72)), cur = useRef<Mode>(''), [mode, setMode] = useState<Mode>(''), [answered, setAnswered] = useState(false);

  useEffect(() => { spots.current = (['music', 'agents', 'time'] as const).map(i => [i, document.getElementById(i)!] as [Mode, HTMLElement]).filter(s => s[1]); }, []);
  useEffect(() => {
    const el = row.current!, o = new ResizeObserver(() => {
      const n = el.offsetWidth, q = w.current; if (!q.x || view.still) { q.x = n; shape.current?.set(n, 52, 26); root.current!.classList.add('on'); } q.to = n;
    });
    o.observe(el); return () => o.disconnect();
  }, []);

  useTick(root, dt => {
    const q = w.current; if (!q.still) { q.step(dt); shape.current?.set(q.x, 52, 26); }
    let m: Mode = ''; const mid = view.h * 0.45; for (const [n, el] of spots.current) { const b = el.getBoundingClientRect(); if (b.top < mid && b.bottom > mid) m = n; }
    if (m !== cur.current) { cur.current = m; out.current.to = m ? 1 : 0; if (m) setMode(m); } if (live.answered !== answered) setAnswered(live.answered);
    const s = out.current, e = side.current!; if (!s.still) s.step(dt);
    e.style.transform = `translateX(${(q.x / 2 + 12 - (1 - s.x) * 52).toFixed(1)}px) scale(${clamp(0.3 + s.x * 0.7, 0, 1.2).toFixed(3)})`; e.style.opacity = String(clamp(s.x * 2)); e.style.visibility = s.x > 0.02 ? 'visible' : 'hidden';
    if (s.x < 0.02) return;
    if (disc.current) disc.current.style.transform = `rotate(${live.angle.toFixed(1)}deg)`;
    if (ring.current) ring.current.style.strokeDashoffset = String(100 * live.run);
    if (bars.current) [...bars.current.children].forEach((b, i) => { (b as HTMLElement).style.transform = `scaleY(${(0.25 + clamp(live.level[2 + i * 5] * 1.4) * 0.75).toFixed(2)})`; });
  });

  return (
    <header id="nav" ref={root}>
      <Island w={560} h={52} r={26} shape={shape}>
        <div ref={row} className="row">
          <a className="brand" href={home + '#top'} aria-label="Kelp, back to the top"><span className="head"><Otter move="idle_s" then="wave_s" /></span>Kelp</a>
          <nav>
            <a className="x" href={home + '#music'}>Music</a><a className="x" href={home + '#pouch'}>Pouch</a><a className="x" href={home + '#agents'}>Agents</a>
            <a href={docs ? '#start' : 'docs/'}>Docs</a>
            <a className="gh" href={GITHUB} aria-label={stars === null ? 'Kelp on GitHub' : `Kelp on GitHub, ${stars} stars`}><Icon n="github-logo-fill" s={20} />{stars !== null && <span>{short(stars)}</span>}</a>
          </nav>
          <a className="get" href={home + SETUP} download aria-label="Download for Windows"><Icon n="download-simple-bold" s={17} /><span>Download</span></a>
        </div>
      </Island>
      <div className="side" ref={side} aria-hidden="true">
        {mode === 'music' && <><img ref={disc} src={art('disc')} alt="" /><span className="bars" ref={bars}><i /><i /><i /><i /></span></>}
        {mode === 'agents' && <><Icon n="simple-icons_claude" s={20} /><em className={answered ? 'ok' : ''} /></>}
        {mode === 'time' && <svg viewBox="0 0 44 44"><circle cx="22" cy="22" r="14" /><circle ref={ring} cx="22" cy="22" r="14" pathLength="100" strokeDasharray="100" /></svg>}
      </div>
    </header>
  );
}
