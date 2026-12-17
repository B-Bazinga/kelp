import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { Download, Footer } from './App';
import { GITHUB, way } from './config';
import { pages, words, type Page } from './guide';
import { Icon } from './Icon';
import { Nav } from './Nav';
import { Otter } from './Otter';

function Copy({ text }: { text: string }) {
  const [done, set] = useState(false), t = useRef(0);
  const go = () => navigator.clipboard.writeText(text).then(() => { set(true); clearTimeout(t.current); t.current = window.setTimeout(() => set(false), 1600); }, () => {});
  return <button className="copy" onClick={go} aria-label={`Copy ${text.split('\n').length > 1 ? 'these lines' : text}`}><Icon n={done ? 'check-bold' : 'copy-fill'} s={17} /><span aria-live="polite">{done ? 'Copied' : 'Copy'}</span></button>;
}

type Hit = { page: Page; part?: string; title: string; near: string; at: number; score: number };
/** Finds every word that was typed. Titles count most, then the beginnings of words. */
function search(all: { page: Page; part?: string; title: string; text: string }[], q: string): Hit[] {
  const ws = q.toLowerCase().split(/\s+/).filter(Boolean); if (!ws.length) return []; const out: Hit[] = [];
  for (const e of all) {
    const t = e.title.toLowerCase(), b = e.text.toLowerCase(), g = e.page.title.toLowerCase(); let score = 0; for (const w of ws) { const s = (t.includes(w) ? 12 : 0) + (g.includes(w) ? 3 : 0) + (new RegExp(`(^|[^a-z0-9])${w.replace(/[^\p{L}\p{N}]/gu, '\\$&')}`, 'u').test(b) ? 3 : b.includes(w) ? 1 : 0); if (!s) { score = 0; break; } score += s; } if (!score) continue;
    const at = Math.max(0, b.indexOf(ws[0])), from = at < 48 ? 0 : e.text.indexOf(' ', at - 40) + 1; out.push({ ...e, near: (from ? '… ' : '') + e.text.slice(from, from + 120) + (e.text.length > from + 120 ? ' …' : ''), at: 0, score });
  }
  return out.sort((a, b) => b.score - a.score).slice(0, 7);
}
function Marked({ t, q }: { t: string; q: string }) { const ws = q.split(/\s+/).filter(w => w.length > 1).map(w => w.replace(/[^\p{L}\p{N}]/gu, '\\$&')); if (!ws.length) return t; return t.split(new RegExp(`(${ws.join('|')})`, 'giu')).map((x, i) => (i % 2 ? <mark key={i}>{x}</mark> : x)); }

function Search({ all, here, open, close }: { all: Page[]; here: string; open: boolean; close: () => void }) {
  const box = useRef<HTMLDialogElement>(null), [q, setQ] = useState(''), [on, setOn] = useState(0);
  const list = useMemo(() => all.flatMap(p => [{ page: p, title: p.title, text: p.lead + ' ' + words(p.intro) }, ...p.parts.map(s => ({ page: p, part: s.id, title: s.title, text: words(s.body) }))]), [all]), hits = useMemo(() => search(list, q), [list, q]);
  const start: Hit[] = useMemo(() => [['pouch', 'paste'], ['agents', 'connect'], ['keys', 'anywhere'], ['move', 'drag'], ['help', 'no-music']].map(([p, s]) => { const page = all.find(x => x.id === p)!, part = page.parts.find(x => x.id === s)!; return { page, part: s, title: part.title, near: '', at: 0, score: 0 }; }), [all]), rows = q.trim() ? hits : start;
  useEffect(() => { const d = box.current!; if (open && !d.open) { d.showModal(); setQ(''); setOn(0); } else if (!open && d.open) d.close(); }, [open]); useEffect(() => { setOn(0); }, [q]); useEffect(() => { document.getElementById('hit' + on)?.scrollIntoView({ block: 'nearest' }); }, [on]);
  const to = (h: Hit) => way(here, h.page.id) + (h.part ? '#' + h.part : '');
  const key = (e: KeyboardEvent) => { if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); setOn(o => (o + (e.key === 'ArrowDown' ? 1 : -1) + rows.length) % Math.max(1, rows.length)); } else if (e.key === 'Enter' && rows[on]) { e.preventDefault(); document.getElementById('hit' + on)?.click(); } };
  return <dialog ref={box} className="find" aria-label="Search the guide" onClose={close} onClick={e => { if (e.target === box.current) close(); }}><div className="find-in">
    <div className="find-top"><Icon n="magnifying-glass-bold" s={19} /><input autoFocus value={q} onChange={e => setQ(e.target.value)} onKeyDown={key} placeholder="Search the guide" aria-label="Search the guide" role="combobox" aria-expanded="true" aria-controls="hits" aria-activedescendant={rows.length ? 'hit' + on : undefined} spellCheck={false} /><button onClick={close}><kbd>Esc</kbd></button></div>
    <div className="hits" id="hits" role="listbox" aria-label={q.trim() ? 'Found' : 'Often looked up'}>{!q.trim() && <p className="hint">Often looked up</p>}
      {rows.map((h, i) => <a key={h.page.id + h.part} id={'hit' + i} role="option" aria-selected={i === on} href={to(h)} onMouseMove={() => setOn(i)} onClick={close}><b><Marked t={h.title} q={q} /></b><span>{h.part ? h.page.title : 'Page'}</span>{h.near && <small><Marked t={h.near} q={q} /></small>}</a>)}
      {!rows.length && <div className="none"><Otter move="idle" style={{ width: 67, height: 86 }} /><p><b>Nothing about “{q.trim()}”</b>Try a shorter word, or <a href={GITHUB + '/issues'}>ask on GitHub</a>.</p></div>}</div>
  </div></dialog>;
}

export const guide = (home = '') => pages(() => <Download home={home} />, Copy);
const order = guide();

/** The list of pages, in groups. */
const List = ({ here }: { here: string }) => <>{[...new Set(order.map(p => p.group))].map(g => <div key={g}><p>{g}</p>{order.filter(p => p.group === g).map(p => <a key={p.id} href={way(here, p.id)} aria-current={p.id === here ? 'page' : undefined}>{p.short ?? p.title}</a>)}</div>)}</>;

export function Docs({ id }: { id: string }) {
  const home = id === 'start' ? '../' : '../../', all = useMemo(() => guide(home), [home]), n = all.findIndex(p => p.id === id), page = all[n], [at, set] = useState(page.parts[0].id), [finding, find] = useState(false), prev = all[n - 1], next = all[n + 1], menu = useRef<HTMLDetailsElement>(null);
  useEffect(() => {
    // Older links pointed into one long page.
    const old = location.hash.slice(1); if (id === 'start' && all.some(p => p.id === old && old !== 'start')) return location.replace(way(id, old));
    const f = () => { let on = page.parts[0].id; for (const s of page.parts) { const e = document.getElementById(s.id); if (e && e.getBoundingClientRect().top < innerHeight * 0.22) on = s.id; } if (scrollY + innerHeight > document.documentElement.scrollHeight - 40) on = page.parts.at(-1)!.id; set(on); }; f();
    const k = (e: globalThis.KeyboardEvent) => { const t = e.target as HTMLElement; if ((e.key === '/' && !/INPUT|TEXTAREA/.test(t.tagName)) || (e.key === 'k' && (e.ctrlKey || e.metaKey))) { e.preventDefault(); find(true); } };
    addEventListener('scroll', f, { passive: true }); addEventListener('keydown', k); return () => { removeEventListener('scroll', f); removeEventListener('keydown', k); };
  }, []);
  const Find = <button className="finder" onClick={() => find(true)}><Icon n="magnifying-glass-bold" s={16} />Search<kbd>/</kbd></button>;
  return <><Nav docs={way(id, 'start')} home={home} />
    <main className="docs">
      <header className="cap"><div className="g"><div className="cap-t"><h1>{page.title}</h1><p className="lead">{page.lead}</p></div><div className={'cap-o ' + page.move}><Otter move={page.move} first={page.first} then={page.then} hops /></div></div></header>
      <div className="g">
        <aside className="left"><div className="stick">{Find}<nav aria-label="Pages of the guide"><List here={id} /></nav></div></aside>
        <div className="small">{Find}<details ref={menu}><summary>{page.short ?? page.title}<Icon n="caret-down-bold" s={14} /></summary><nav aria-label="Pages of the guide"><List here={id} /></nav></details></div>
        <article>
          {page.intro && <div className="intro">{page.intro}</div>}
          {page.parts.map(s => <section key={s.id} id={s.id}><h2><a href={'#' + s.id}>{s.title}<Icon n="link-bold" s={18} /></a></h2>{s.body}</section>)}
          <nav className="turn" aria-label="Next and previous page">{prev ? <a href={way(id, prev.id)} rel="prev"><span><Icon n="caret-left-bold" s={13} />Back</span><b>{prev.title}</b></a> : <i />}{next ? <a href={way(id, next.id)} rel="next"><span>Next<Icon n="caret-right-bold" s={13} /></span><b>{next.title}</b></a> : <a href={GITHUB + '/issues'}><span>Still stuck?<Icon n="caret-right-bold" s={13} /></span><b>Ask on GitHub</b></a>}</nav>
        </article>
        <aside className="right"><nav className="stick" aria-label="On this page"><p>On this page</p>{page.parts.map(s => <a key={s.id} href={'#' + s.id} aria-current={at === s.id ? 'true' : undefined}>{s.title}</a>)}<a className="say-so" href={GITHUB + '/issues'}><Icon n="github-logo-fill" s={16} />Tell us what is missing</a></nav></aside>
      </div>
    </main>
    <Search all={all} here={id} open={finding} close={() => find(false)} /><Footer here={id} home={home} /></>;
}
