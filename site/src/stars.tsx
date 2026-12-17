import { GithubStars, GithubStarsIcon, GithubStarsLogo, GithubStarsNumber, GithubStarsParticles } from '@animate-ui/react/primitives/github-stars';
import { StarIcon } from '@hugeicons/core-free-icons';
import { HugeiconsIcon } from '@hugeicons/react';
import { useEffect, useState, type ComponentProps } from 'react';
import { GITHUB, REPO } from './config';

// One number for the whole page. It is asked for when the page opens, every five minutes while it is being looked at, and when somebody
// comes back to the tab, most likely from pressing the star. GitHub allows 60 questions an hour, so the answer is shared between tabs.
const KEY = 'kelp stars', FRESH = 5 * 60_000; type Seen = { n: number | null; at: number };
let seen: Seen = { n: null, at: 0 }, asking = false, started = false; const told = new Set<(n: number | null) => void>();
const keep = (s: Seen) => { seen = s; told.forEach(f => f(s.n)); };
const recall = () => { try { const s = JSON.parse(localStorage.getItem(KEY) ?? 'null') as Seen | null; if (s && s.at > seen.at) keep(s); } catch { /* storage is off */ } };
async function ask(age: number) {
  recall(); if (asking || document.hidden || Date.now() - seen.at < age) return; asking = true; let n = seen.n;
  // A repository that is not public yet has no stars.
  try { const r = await fetch(`https://api.github.com/repos/${REPO}`, { headers: { Accept: 'application/vnd.github+json' } }); if (r.ok) n = ((await r.json()) as { stargazers_count: number }).stargazers_count; else if (r.status === 404) n = 0; } catch { /* no connection: keep the last number */ }
  asking = false; keep({ n, at: Date.now() }); try { localStorage.setItem(KEY, JSON.stringify(seen)); } catch { /* storage is off */ }
}
function listen() { if (started) return; started = true; ask(FRESH); setInterval(() => ask(FRESH), 60_000); document.addEventListener('visibilitychange', () => ask(30_000)); addEventListener('storage', e => { if (e.key === KEY) recall(); }); }

const Star = (p: Omit<ComponentProps<typeof HugeiconsIcon>, 'icon'>) => <HugeiconsIcon icon={StarIcon} strokeWidth={2} size={18} {...p} />;
/** The GitHub Stars Button from Animate UI (animate-ui.com): the number rolls up, the star fills with it and sparks fly once it is full. The colours are in styles.css. */
export function StarButton({ big }: { big?: boolean }) {
  const [n, set] = useState<number | null>(null);
  useEffect(() => { told.add(set); listen(); set(seen.n); return () => { told.delete(set); }; }, []);
  const on = n !== null && n > 0;
  // The key starts it afresh when the number arrives, so it counts from zero.
  return (
    <GithubStars key={String(on)} asChild value={n ?? 0}>
      <a className={big ? 'ghstars big' : 'ghstars'} href={GITHUB} target="_blank" rel="noreferrer noopener" aria-label={n === null ? 'Kelp on GitHub' : `Kelp on GitHub, ${n} ${n === 1 ? 'star' : 'stars'}`}>
        <GithubStarsLogo />
        {n !== null && <GithubStarsNumber className="n" />}
        {on ? <GithubStarsParticles className="spark"><GithubStarsIcon icon={Star} className="s" color="var(--gold)" /></GithubStarsParticles> : <Star className="s" aria-hidden="true" />}
      </a>
    </GithubStars>
  );
}
