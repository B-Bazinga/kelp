import { useEffect, useMemo, useRef, useState, type DragEvent } from 'react';
import INDEX from '../../widgets/index.json';
import { GITHUB, REPO } from './config';
import { pic, ready, useTick, view } from './engine';
import { Icon } from './Icon';
import { End, Island } from './Island';
import { Otter, sheets } from './Otter';
import { act, clockNow, draw, find, read, vars, type Draw, type Hit, type V, type Vars, type Widget } from './widget';

const SHELF = INDEX.map(read), FIRST = 6;
/** What joined the library after this page was built. One that this page cannot read is left out. */
const fresh = async () => { const r = await fetch(`https://raw.githubusercontent.com/${REPO}/main/widgets/index.json`); if (!r.ok) return []; const all: unknown = await r.json(); return (Array.isArray(all) ? all : []).slice(0, 500).flatMap(w => { try { return [read(w)]; } catch { return []; } }).filter(w => !SHELF.some(s => s.id === w.id)); };

// The icons are only fetched once somebody comes near the library.
let icons: Record<string, string> | null = null, asked = false; const paths = new Map<string, Path2D>(), waiting = new Set<() => void>();
const fetchIcons = () => { if (!asked) { asked = true; import('./widget-icons.json').then(m => { icons = m.default; waiting.forEach(f => f()); }); } };
const shape = (n: string) => { if (!icons) { fetchIcons(); return; } const k = Object.hasOwn(icons, n) ? n : 'puzzle-piece'; let p = paths.get(k); if (!p) paths.set(k, (p = new Path2D(icons[k]))); return p; };
/** An icon of the library, for the parts of the page that are not a canvas. */
function Glyph({ n, s }: { n: string; s: number }) { const [, again] = useState(0); useEffect(() => { const f = () => again(x => x + 1); if (icons) f(); else waiting.add(f); return () => { waiting.delete(f); }; }, []); const d = icons ? icons[n] ?? icons['puzzle-piece'] : ''; return <svg width={s} height={s} viewBox="0 0 1000 1000" fill="currentColor" aria-hidden="true"><path d={d} /></svg>; }

type Props = { w: Widget; /** How much room there is above and below it. */ top: number; tall: number; live?: boolean; awake?: boolean; kept?: Vars; change?: (set: [string, V][]) => void; say?: (words: string) => void };
/** One widget on a canvas. What can be clicked or typed in lies over it as real buttons and fields. */
function Face({ w, top, tall, live = false, awake = live, kept, change, say }: Props) {
  const box = useRef<HTMLDivElement>(null), cv = useRef<HTMLCanvasElement>(null), [hits, setHits] = useState<Hit[]>([]), s = useRef({ k: 1, wait: 0, t: 0, drawn: '', same: '', ease: new Map<string, number>(), over: '', down: '', busy: true, v: new Map() as Vars });
  useEffect(() => { s.current.ease.clear(); s.current.busy = true; }, [w]); useEffect(() => { s.current.busy = true; }, [kept, w]);
  useEffect(() => { const f = () => { s.current.busy = true; }; waiting.add(f); document.fonts?.ready.then(f); fetchIcons(); return () => { waiting.delete(f); }; }, []);
  useTick(box, dt => {
    const a = s.current, c = cv.current!, g = c.getContext('2d')!; if (!c.width) return; const run = awake && !view.still; if (run) a.t += dt; a.wait -= dt;
    const d = new Date(), beat = w.ticks ? d.getSeconds() : d.getMinutes(); if (!(a.busy || (run && w.moves) || (run && w.poses && a.wait <= 0) || a.drawn !== String(beat))) return;
    a.drawn = String(beat); a.wait = 1 / 12; a.busy = false; const now = clockNow(run || a.t ? a.t : 2.6); a.v = vars(w, kept ?? (live ? new Map() : w.keep), now);
    const o: Draw = {
      live, over: a.over, down: a.down, icon: n => { const p = shape(n); if (!p) a.busy = true; return p; },
      ease: (key, to) => { if (!live || view.still) return to; const was = a.ease.get(key) ?? (key.endsWith('v') ? 0 : to); const x = Math.abs(to - was) < 0.002 ? to : was + (to - was) * (1 - Math.exp(-dt * 14)); a.ease.set(key, x); if (x !== to) a.busy = true; return x; },
      pebble: (g, move, x, y, size, t) => { const n = sheets[move] ? move : 'idle', m = sheets[n], im = pic(n); if (!ready(im)) { a.busy = true; return; } const f = Math.floor(t * m.fps) % m.frames, real = size * a.k, k = (real >= 0.9 ? Math.max(1, Math.round(real)) : real) / a.k; g.imageSmoothingEnabled = k * a.k < 1.9; g.imageSmoothingQuality = 'high'; g.drawImage(im, (f % m.cols) * m.w, Math.floor(f / m.cols) * m.h, m.w, m.h, x + ((m.mid - m.w / 2) / m.z) * k, y - (m.h / m.z) * k, (m.w / m.z) * k, (m.h / m.z) * k); },
    };
    g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, c.width, c.height); g.setTransform(a.k, 0, 0, a.k, 20 * a.k, top * a.k); let list: Hit[] = []; try { list = draw(g, w, a.v, now, o); } catch { /* A widget that cannot be drawn stays empty. */ }
    if (live) { const same = list.map(h => [h.key, h.x | 0, h.y | 0, h.w | 0, h.h | 0, h.say, h.value, h.keep].join()).join('|'); if (same !== a.same) { a.same = same; setHits(list); } }
  }, b => { const c = cv.current!, k = (b.width * view.dpr) / 680, n = Math.round(b.width * view.dpr); if (n && c.width !== n) { c.width = n; c.height = Math.round(tall * k); } s.current.k = k; s.current.busy = true; });
  const click = (h: Hit) => { if (!h.tap) return; const r = act(h.tap, s.current.v, clockNow(s.current.t), h.i); if (r.set.length) change?.(r.set); if (r.open?.startsWith('https://')) window.open(r.open, '_blank', 'noopener,noreferrer'); if (r.copy !== undefined) navigator.clipboard?.writeText(r.copy).then(() => say?.('Copied'), () => {}); if (r.timer) say?.(`In Kelp this starts a timer: ${r.timer}`); };
  const feel = (over: string, down: string) => { Object.assign(s.current, { over, down, busy: true }); };
  return <div ref={box} className="face" style={{ aspectRatio: `680/${tall}` }}><canvas ref={cv} aria-hidden="true" />
    {live && hits.map(h => h.keep !== undefined ? <input key={h.key} value={h.value} placeholder={h.hint} aria-label={h.hint || h.keep} maxLength={200} spellCheck={false} style={{ left: 20 + h.x, top: top + h.y, width: h.w, height: h.h }} onChange={e => change?.([[h.keep!, e.target.value]])} />
      : <button key={h.key} aria-label={h.say} style={{ left: 20 + h.x, top: top + h.y, width: h.w, height: h.h, borderRadius: h.r }} onClick={() => click(h)} onPointerEnter={() => feel(h.key, '')} onPointerLeave={() => feel('', '')} onPointerDown={() => feel(h.key, h.key)} onPointerUp={() => feel(h.key, '')} />)}</div>;
}

const save = (w: Widget) => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([w.source + '\n'], { type: 'application/json' })); a.download = w.id + '.json'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000); };
const BAR = ['music-notes', 'tote', 'camera', 'timer', 'terminal-window', 'squares-four'];

function Card({ w, on, pick, small }: { w: Widget; on: boolean; pick: () => void; small?: string }) {
  const [over, set] = useState(false);
  return <li className={'card' + (on ? ' on' : '')} onPointerEnter={() => set(true)} onPointerLeave={() => set(false)}><button className="try" onClick={pick} aria-pressed={on} aria-label={`Try ${w.name}`}><Face w={w} top={14} tall={196} awake={over} /></button><div className="about"><b>{w.name}</b><p>{small ?? w.about}</p></div><button className="save" onClick={() => save(w)} aria-label={`Download ${w.name}`} title="Download"><Icon n="download-simple-bold" s={18} /></button></li>;
}

/** The library. Every widget in it works right here, and so does one that somebody drops on the page. */
export function Widgets() {
  const [shelf, setShelf] = useState(SHELF), [own, setOwn] = useState<Widget[]>([]), [on, setOn] = useState(SHELF.find(w => w.id === 'water') ?? SHELF[0]), [kind, setKind] = useState('All'), [all, setAll] = useState(false), [kept, setKept] = useState<Record<string, Vars>>({}), [note, setNote] = useState(''), [err, setErr] = useState(''), [over, setOver] = useState(false), [copied, setCopied] = useState(false), file = useRef<HTMLInputElement>(null), stage = useRef<HTMLDivElement>(null), timer = useRef(0);
  const list = useMemo(() => shelf.filter(w => kind === 'All' || w.kind === kind), [shelf, kind]), kinds = useMemo(() => ['All', ...new Set(shelf.map(w => w.kind).filter(Boolean))], [shelf]), seen = kind === 'All' && !all ? list.slice(0, FIRST) : list, mine = own.includes(on), host = [...new Set(on.fetch.map(f => f.host))].join(' and ');
  // Asked only when somebody comes near this part of the page.
  useEffect(() => { const o = new IntersectionObserver(e => { if (!e.some(x => x.isIntersecting)) return; o.disconnect(); fresh().then(n => { if (n.length) setShelf([...SHELF, ...n]); }, () => {}); }, { rootMargin: '600px' }); o.observe(stage.current!); return () => o.disconnect(); }, []);
  const tell = (t: string) => { setNote(t); clearTimeout(timer.current); timer.current = window.setTimeout(() => setNote(''), 3200); };
  const look = () => { const b = stage.current!.getBoundingClientRect(); if (b.top < 60 || b.top > innerHeight * 0.6) stage.current!.scrollIntoView({ behavior: view.still ? 'auto' : 'smooth', block: 'center' }); };
  const pick = (w: Widget) => { setOn(w); setNote(''); look(); };
  const change = (set: [string, V][]) => setKept(k => { const m = new Map(k[on.id]); for (const [n, v] of set) m.set(n, typeof v === 'string' ? v.slice(0, 200) : v); return { ...k, [on.id]: m }; });
  const take = (s: string) => { try { const w = find(s); setErr(''); setOwn(l => [w, ...l.filter(o => o.id !== w.id)]); setKept(k => ({ ...k, [w.id]: new Map() })); pick(w); } catch (e) { setErr((e as Error).message); } };
  const open = (f?: File | null) => { if (!f) return; if (f.size > 65536) setErr('The file is larger than 64 KB.'); else f.text().then(take); };
  const drop = (e: DragEvent) => { e.preventDefault(); setOver(false); const f = e.dataTransfer.files[0]; if (f) open(f); else { const t = e.dataTransfer.getData('text/plain'); if (t) take(t); } };
  const lesson = () => import('../../widgets/FORMAT.md?raw').then(m => navigator.clipboard.writeText(`${m.default}\n## Your task\n\nWrite one Kelp widget. Answer with the JSON object only. The widget: (write here what it should show)\n`)).then(() => { setCopied(true); setTimeout(() => setCopied(false), 2200); }, () => setErr('Your browser did not let the page copy.'));
  // GitHub opens its own page for a new file with the widget already in it. A long one is copied instead, because addresses have a limit.
  const send = () => { const s = JSON.stringify({ ...JSON.parse(on.source), id: on.id }, null, 2) + '\n', q = encodeURIComponent(s), u = `${GITHUB}/new/main/widgets?filename=${on.id}.json`; if (q.length < 6000) window.open(`${u}&value=${q}`, '_blank', 'noopener,noreferrer'); else navigator.clipboard.writeText(s).then(() => { tell('It is long, so it was copied. Paste it on the page that opens.'); window.open(u, '_blank', 'noopener,noreferrer'); }, () => {}); };
  return (
    <section id="widgets"><div className="w">
      <div className="top"><h2>Pick a widget,<br />or make one</h2><p className="lead">Each one is a tab in your island. Try them here first: they work the same way on your desktop.</p></div>
      <div className="show" ref={stage}>
        <div className="fit"><Island w={680} h={236} r={32}><div className="bar">{BAR.map(n => <span key={n}><Glyph n={n} s={17} /></span>)}<span key={on.id} className="on new"><Glyph n={on.icon} s={17} /></span><span className="dim"><Glyph n="plus" s={14} /></span><End /></div><Face key={on.id} w={on} top={48} tall={236} live kept={kept[on.id]} change={change} say={tell} /></Island></div>
        <div className="info"><div><h3>{on.name}</h3><p>{on.about}</p><p className="small">{host ? `Shows example numbers here. In Kelp it asks ${host}.` : 'It stays on your PC and asks nobody.'}</p></div><div className="do"><button className="btn go" onClick={() => save(on)}><Icon n="download-simple-bold" s={18} />Download</button>{mine && <button className="btn line" onClick={send}>Send it to the library</button>}<p aria-live="polite">{note || (mine ? 'Yours, and only in this browser so far.' : on.by ? `By ${on.by}` : '')}</p></div></div>
      </div>
      <div className="kinds" role="group" aria-label="Kinds of widgets">{kinds.map(k => <button key={k} aria-pressed={k === kind} onClick={() => setKind(k)}>{k}</button>)}</div>
      <ul className="shelf">{own.map(w => <Card key={'own' + w.id} w={w} on={w === on} pick={() => pick(w)} small="You brought this one. It is gone when you close the page." />)}{seen.map(w => <Card key={w.id} w={w} on={w === on} pick={() => pick(w)} />)}</ul>
      {seen.length < list.length && <button className="btn line more" onClick={() => setAll(true)}>Show all {list.length}</button>}
      <div className={'bring' + (over ? ' over' : '')} onDragOver={e => { e.preventDefault(); setOver(true); }} onDragLeave={e => { if (!e.currentTarget.contains(e.relatedTarget as Node)) setOver(false); }} onDrop={drop}>
        <Otter move="work" hops /><div><h3>Made one? Drop it here</h3><p>You see at once if it works, and can send it to the library for everyone. A widget is a small text file that can only draw, so it cannot harm a PC.</p>
          <div className="acts"><button className="btn go" onClick={() => file.current!.click()}>Choose a file</button><button className="btn line" onClick={lesson}>{copied ? 'Copied' : 'Copy instructions for a chat'}</button><input ref={file} type="file" accept=".json,.txt,.md,application/json" hidden onChange={e => { open(e.target.files?.[0]); e.target.value = ''; }} /></div><p className="err" role="alert">{err}</p></div>
      </div>
    </div></section>
  );
}
