import { useEffect, useRef, useState } from 'react';
import { Agents } from './Agents';
import { GITHUB, SETUP, SOCIAL, way } from './config';
import { loaded, useTick, view, warm } from './engine';
import { Icon } from './Icon';
import { Music } from './Music';
import { Nav } from './Nav';
import { Otter } from './Otter';
import { Pouch } from './Pouch';
import { Sizes } from './Sizes';
import { Time } from './Time';
import { Swim } from './Swim';
import { Water } from './Water';
import { Widgets } from './Widgets';

/** Starts the download straight away and says what happens next. */
export function Download({ soon }: { /** Names the systems that come next. */ soon?: boolean }) { const [went, go] = useState(false); return <div className="dl"><a className="btn go" href={SETUP} onClick={() => go(true)}><Icon n="download-simple-bold" s={20} />Download for Windows</a>{soon && <p className="soon in"><Icon n="apple-logo-fill" s={21} /><Icon n="linux-logo-fill" s={21} />Mac and Linux are coming soon</p>}<p aria-live="polite" className={went ? 'in' : ''}>{went && <>On its way. Open it when it lands, and Pebble does the rest.</>}</p></div>; }

function Hero() {
  const root = useRef<HTMLElement>(null), h1 = useRef<HTMLHeadingElement>(null);
  // The curtain goes up once the painting and Pebble are there, or after a moment on a slow line.
  useEffect(() => { const go = () => root.current?.classList.add('ready'); const t = setTimeout(go, 1500); loaded('cove_clear', 'float').then(() => { requestAnimationFrame(go); warm(['bigfish', 'swim', 'stage_sunset', 'phones', 'dance', 'disc', 'light', 'cover_low', 'cover_night', 'night_cove', 'work', 'sleep', 'sleep_s', 'work_s', 'dance_s', 'sea_floor', 'nap', 'idle', 'wave', 'wave_s', 'fish', 'jelly', 'stage_aurora', 'stage_reef', 'stage_rain']); }); return () => clearTimeout(t); }, []);
  useTick(root, () => { if (!view.still) h1.current!.style.transform = `translateY(${(view.y * 0.22).toFixed(1)}px)`; });
  return <section id="top" className="hero" ref={root}><h1 ref={h1}><span className="ln"><span>Keep your</span></span><span className="ln"><span>day afloat</span></span></h1><Water name="cove_clear" line={310} fish={5} className="cove" /><div className="raft"><Otter move="float" hops /></div>
    <div className="cta"><p className="lead">A free dynamic island for Windows. It holds your music, files, timers and coding agents at the top of your screen.</p><div className="acts"><a className="btn go" href={SETUP}><Icon n="download-simple-bold" s={19} />Download for Windows</a><a className="btn line" href="#sizes">See what it does</a></div></div></section>;
}
function Light() {
  return <section id="light"><div className="w"><div className="top"><h2>Light enough<br />to forget</h2><p className="lead">Measured on the finished app, on an ordinary laptop, with the island on screen.</p></div><dl>
    <div className="big"><dd>11<small> MB</small></dd><dt>Memory at rest</dt><Otter move="sleep" /></div><div><dd>0.04%</dd><dt>Processor at rest</dt></div><div><dd>0.2 s</dd><dt>From click to on screen</dt></div><div><dd>4.4 MB</dd><dt>The whole installer</dt></div><div><dd>0</dd><dt>Accounts, trackers or adverts</dt></div></dl></div></section>;
}
function Get() { return <section id="get"><div className="tx"><h2>Free, open<br />and yours</h2><Download soon /></div><Water name="sea_floor" fish={4} className="floor" /><div className="bed"><Otter move="sleep" first="nap" hops /></div></section>; }

const DOCS: [string, string][] = [['start', 'Getting started'], ['music', 'Music and scenes'], ['pouch', 'The Pouch'], ['camera', 'Screenshots and photos'], ['timers', 'Timers'], ['agents', 'Coding agents'], ['widgets', 'Widgets']], HELP: [string, string][] = [['keys', 'Shortcuts'], ['line', 'Command line'], ['help', 'Troubleshooting'], ['move', 'Move, hide and quit']];
/** `here` is the page of the guide this stands on, if it is one. */
export function Footer({ here, home: h = '' }: { here?: string; home?: string }) {
  const to = (id: string) => (here ? way(here, id) : id === 'start' ? 'docs/' : `docs/${id}/`);
  return <footer><div className="w"><div className="me"><span className="head"><Otter move="idle" then="wave" hops /></span><b>Kelp</b><p>Your day, held at the top of the screen.</p></div>
    <div><h3>Docs</h3>{DOCS.map(([id, n]) => <a key={id} href={to(id)}>{n}</a>)}</div><div><h3>More help</h3>{HELP.map(([id, n]) => <a key={id} href={to(id)}>{n}</a>)}</div>
    <div><h3>Kelp</h3><a href={SETUP}>Download</a><a href={h + '#light'}>Performance</a><a href={GITHUB}>Source code</a><a href={GITHUB + '/issues'}>Report a problem</a></div>
    <nav className="social" aria-label="Kelp elsewhere">{SOCIAL.map(([n, u, i]) => <a key={n} href={u} target="_blank" rel="noreferrer noopener" aria-label={n} title={n}><Icon n={i} s={24} /></a>)}</nav></div></footer>;
}
export function App() { return <><Nav /><main><Hero /><Swim /><Sizes /><Music /><Pouch /><Agents /><Time /><Widgets /><Light /><Get /></main><Footer /></>; }
