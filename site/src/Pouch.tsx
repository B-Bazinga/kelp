import { useLayoutEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react';
import { clamp, mix, useTick, view } from './engine';
import { Icon } from './Icon';
import { Keys } from './Keys';
import { Island, PouchTop, Tile, type TileData } from './Island';

const FILE: TileData = { id: 'photo', pic: 'cover_tab', name: 'site-photo.jpg', meta: 'Image, 3.1 MB' };
const START: TileData[] = [
  { id: 'pdf', icon: 'file-pdf-fill', name: 'Contract draft.pdf', meta: 'PDF' },
  { id: 'text', text: 'Call the harbour office about the mooring before Friday', name: 'Call the harbour office', meta: 'Text' },
  { id: 'link', icon: 'link-bold', name: 'github.com/rust-lang', meta: 'Link' },
  { id: 'code', code: true, text: 'const tide = (t) => Math.sin(t / 620) * 4;', name: 'const tide = (t)', meta: 'Code' },
  { id: 'dir', icon: 'folder-fill', name: 'Invoices', meta: '3 files' },
];
const useLayout = typeof window === 'undefined' ? () => {} : useLayoutEffect;

/** A hand drops the file in, until somebody takes over. */
export function Pouch() {
  const tray = useRef<HTMLDivElement>(null), drop = useRef<HTMLDivElement>(null), hand = useRef<HTMLDivElement>(null), mouth = useRef<HTMLDivElement>(null), row = useRef<HTMLDivElement>(null);
  const [items, setItems] = useState(START), old = useRef(new Map<string, number>());
  const s = useRef({ x: 0, y: 0, r: -4, k: 1, held: null as null | { x: number; y: number; z: number; px: number }, used: false, busy: false, rest: 0, wiped: 0 });
  const put = () => { const a = s.current; drop.current!.style.transform = `translate(${a.x}px,${a.y}px) rotate(${a.r}deg) scale(${a.k})`; };
  const home = () => Object.assign(s.current, { x: 0, y: 0, r: -4, k: 1 });

  // The tiles that were there slide over to make room.
  useLayout(() => {
    const all = [...row.current!.children] as HTMLElement[], before = old.current;
    for (const e of all) {
      const x = before.get(e.dataset.id!), at = e.offsetLeft; if (!before.size || x === at) continue;
      if (x === undefined) e.animate([{ transform: 'scale(.4)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 480, easing: 'cubic-bezier(.3,1.4,.5,1)' }); else e.animate([{ transform: `translateX(${x - at}px)` }, { transform: 'none' }], { duration: 560, easing: 'cubic-bezier(.16,1,.3,1)' });
    }
    old.current = new Map(all.map(e => [e.dataset.id!, e.offsetLeft]));
  }, [items]);

  const swallow = async () => {
    const a = s.current, d = drop.current!, was = a.wiped; a.busy = true;
    await d.animate([{}, { transform: `translate(${a.x * 0.6 - 40}px,-190px) rotate(0) scale(.3)`, opacity: 0 }], { duration: 340, easing: 'cubic-bezier(.5,0,.8,.4)', fill: 'forwards' }).finished;
    mouth.current?.animate([{ transform: 'none' }, { transform: 'scale(.985,1.05)' }, { transform: 'none' }], { duration: 520, easing: 'cubic-bezier(.3,1.5,.5,1)' }); // Somebody may have pressed Clear while it fell.
    if (a.wiped === was) setItems(l => [{ ...FILE, id: 'photo' + Date.now() }, ...l.filter(i => !i.id.startsWith('photo'))].slice(0, 6));
    await new Promise(r => setTimeout(r, 1700)); if (!drop.current) return; home(); d.getAnimations().forEach(x => x.cancel()); put();
    d.animate([{ opacity: 0, transform: 'translateY(60px) rotate(-4deg)' }, {}], { duration: 600, easing: 'cubic-bezier(.16,1,.3,1)' }); a.busy = false; a.rest = 0;
  };
  const full = useRef(START); const wipe = () => { take(); s.current.wiped++; if (items.length) { full.current = items; setItems([]); } else setItems(full.current); };
  const take = () => { s.current.used = true; hand.current!.style.opacity = '0'; };
  const down = (e: PointerEvent) => { const a = s.current; if (a.busy) return; take(); const z = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--z')) || 1; a.held = { x: e.clientX / z - a.x, y: e.clientY / z - a.y, z, px: e.clientX }; drop.current!.setPointerCapture(e.pointerId); a.k = 1.05; put(); };
  const move = (e: PointerEvent) => { const a = s.current, h = a.held; if (!h) return; a.x = e.clientX / h.z - h.x; a.y = e.clientY / h.z - h.y; a.r = mix(a.r, clamp((e.clientX - h.px) * 0.9, -14, 14), 0.3); h.px = e.clientX; put(); };
  const up = () => { const a = s.current; if (!a.held) return; a.held = null; if (a.y < -70) return void swallow(); const d = drop.current!, was = d.style.transform; home(); put(); d.animate([{ transform: was }, { transform: d.style.transform }], { duration: 600, easing: 'cubic-bezier(.2,1.3,.4,1)' }); };
  const key = (e: KeyboardEvent) => { if ((e.key === 'Enter' || e.key === ' ') && !s.current.busy) { e.preventDefault(); take(); swallow(); } };

  useTick(tray, dt => {
    const a = s.current, h = hand.current!.style; if (a.used || a.busy || view.still) return; a.rest += dt;
    const u = clamp((a.rest - 0.9) / 1.15), e = u < 0.5 ? 4 * u ** 3 : 1 - (2 - 2 * u) ** 3 / 2, q = 1 - (1 - clamp(a.rest / 0.8)) ** 3;
    h.transform = `translate(${mix(70, 0, q) + e * -30}px,${mix(60, 0, q) - e * 118}px) scale(${a.rest > 0.8 ? 0.92 : 1})`; h.opacity = u >= 1 ? '0' : '1'; a.x = e * -30; a.y = e * -118; a.r = mix(-4, 2, e); a.k = a.rest > 0.8 ? 1.04 : 1; put(); if (u >= 1) swallow();
  });
  return (
    <section id="pouch"><div className="w split">
      <div className="say"><h2>A pouch for files and copies</h2><p className="lead">Drop something in, switch windows, pull it out. Everything you copied is in there too, and it never leaves your PC. Clear it all, or only the files, text, code or colours.</p><p className="keys"><Keys k="Alt+Shift+V" />opens it anywhere. Arrows choose, Enter pastes.</p></div>
      <div className="fit"><div className="tray" ref={tray}>
        <div className="edge"><div ref={mouth} className="mouth"><Island w={680} h={236} r={32}><PouchTop gone={!items.length} press={wipe} />{!items.length && <p className="none"><b>All clear</b>Changed your mind? Press Undo.</p>}<div className="tiles" ref={row}>{items.map(t => <div key={t.id} data-id={t.id}><Tile t={t} /></div>)}</div></Island></div></div>
        <div className="drop" ref={drop} tabIndex={0} role="button" aria-label="Put this picture in the pouch" onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={up} onKeyDown={key}><Tile t={FILE} /></div>
        <div className="hand" ref={hand} aria-hidden="true"><Icon n="cursor-fill" s={30} /></div>
      </div></div>
    </div></section>
  );
}
