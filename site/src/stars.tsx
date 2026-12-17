import { useEffect, useRef, useState } from 'react';
import { REPO } from './config';
import { mix, view } from './engine';
import { Icon } from './Icon';

// One number for the whole page. It is asked for when the page opens, every five minutes while it is being looked at, and when somebody
// comes back to the tab, most likely from pressing the star. GitHub allows 60 questions an hour, so the answer is shared between tabs.
const KEY = 'kelp stars', FRESH = 5 * 60_000; type Seen = { n: number | null; at: number };
let seen: Seen = { n: null, at: 0 }, asking = false, started = false; const told = new Set<(n: number | null) => void>();
const keep = (s: Seen) => { seen = s; told.forEach(f => f(s.n)); };
const recall = () => { try { const s = JSON.parse(localStorage.getItem(KEY) ?? 'null') as Seen | null; if (s && s.at > seen.at) keep(s); } catch { /* storage is off */ } };
async function ask(age: number) {
  recall(); if (asking || document.hidden || Date.now() - seen.at < age) return; asking = true; let n = seen.n;
  try { const r = await fetch(`https://api.github.com/repos/${REPO}`, { headers: { Accept: 'application/vnd.github+json' } }); if (r.ok) n = ((await r.json()) as { stargazers_count: number }).stargazers_count; else if (r.status === 404) n = null; } catch { /* no connection: keep the last number */ }
  asking = false; keep({ n, at: Date.now() }); try { localStorage.setItem(KEY, JSON.stringify(seen)); } catch { /* storage is off */ }
}
function listen() { if (started) return; started = true; ask(FRESH); setInterval(() => ask(FRESH), 60_000); document.addEventListener('visibilitychange', () => ask(30_000)); addEventListener('storage', e => { if (e.key === KEY) recall(); }); }

export const short = (n: number) => (n < 1000 ? String(n) : (n / 1000).toFixed(n < 10_000 ? 1 : 0).replace('.0', '') + 'k');
/** The star count next to the GitHub logo. It counts up to the number, and the star turns when there is a new one. Without a number it just says Star. */
export function StarCount({ s }: { s: number }) {
  const [n, set] = useState<number | null>(null), [shown, show] = useState(0), from = useRef(0);
  useEffect(() => { const f = (v: number | null) => set(v); told.add(f); listen(); f(seen.n); return () => { told.delete(f); }; }, []);
  useEffect(() => {
    if (n === null) return; const a = from.current, t0 = performance.now(); if (view.still || a === n) { from.current = n; return show(n); } let id = 0;
    const step = (now: number) => { const u = Math.min(1, (now - t0) / 900), v = Math.round(mix(a, n, 1 - (1 - u) ** 4)); from.current = v; show(v); if (u < 1) id = requestAnimationFrame(step); }; id = requestAnimationFrame(step); return () => cancelAnimationFrame(id);
  }, [n]);
  return <span className="stars"><i key={n ?? 'none'} className={n === null ? '' : 'turn'}><Icon n="star-fill" s={s} /></i>{n === null ? 'Star' : <><b>{short(shown)}</b><span className="sr">{n === 1 ? 'star' : 'stars'}</span></>}</span>;
}
