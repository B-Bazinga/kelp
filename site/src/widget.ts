// Reads and draws Kelp's widgets on a canvas. The app does the same in crates/kelp-core/src/widget.rs, and the two have to agree:
// `node check-widgets.mjs` works the sums in widgets/sums.json out here, and `cargo test` does so there.
export type V = number | string | object;
export type Now = { year: number; month: number; day: number; weekday: number; hour: number; minute: number; second: number; /** Seconds since 1970. */ epoch: number; /** Seconds that run smoothly. */ t: number };
export type Vars = Map<string, V>;
type Env = { vars: Vars; now: Now; i: number };
type E = { f: (e: Env) => V; /** Every name it uses. */ names: string[]; fixed?: string };

// ---------------------------------------------------------------- values
const from = (v: unknown): V => typeof v === 'number' || typeof v === 'string' ? v : typeof v === 'boolean' ? +v : v == null ? '' : (v as object);
const num = (v: V) => { if (typeof v === 'number') return Number.isFinite(v) ? v : 0; if (typeof v !== 'string') return 0; const s = v.trim(); if (!/^[+-]?(\d+\.?\d*|\.\d+)(e[+-]?\d+)?$/i.test(s)) return 0; const n = Number(s); return Number.isFinite(n) ? n : 0; };
const yes = (v: V) => typeof v === 'number' ? v !== 0 : v !== '';
export const text = (v: V) => typeof v === 'number' ? String((Number.isFinite(v) ? Math.round(v * 1e6) / 1e6 : 0) || 0) : typeof v === 'string' ? v : '';
const at = (v: V, k: V): V => Array.isArray(v) ? from(v[Math.trunc(Math.max(0, num(k)))]) : typeof v === 'object' && Object.hasOwn(v, text(k)) ? from((v as Record<string, unknown>)[text(k)]) : '';
const list = (v: V): unknown[] => Array.isArray(v) ? v : [];
export const short = (s: string, n: number) => { const one = [...s.split(/\s+/).filter(Boolean).join(' ')]; return one.length <= n ? one.join('') : one.slice(0, n - 1).join('').trimEnd() + '…'; };
/** Days since 1970 for a date such as 2026-12-31. */
const days = (s: string) => { const m = /^(\d+)-(\d+)-(\d+)$/.exec(s.trim().slice(0, 10)); if (!m || +m[2] < 1 || +m[2] > 12 || +m[3] < 1 || +m[3] > 31) return null; return Date.UTC(+m[1], +m[2] - 1, +m[3]) / 864e5; };
const two = (n: number) => String(n).padStart(2, '0');
const clock = (x: number) => { const s = Math.trunc(Math.max(0, x)); return s >= 3600 ? `${Math.trunc(s / 3600)}:${two(Math.trunc(s / 60) % 60)}:${two(s % 60)}` : `${Math.trunc(s / 60)}:${two(s % 60)}`; };
const group = (s: string) => { const [a, b] = s.split(/\.(.*)/s); return a.replace(/\B(?=(\d{3})+$)/g, ',') + (b === undefined ? '' : '.' + b); };
const whole = (v: V, most = Infinity) => Math.trunc(Math.min(most, Math.max(0, num(v))));

// ---------------------------------------------------------------- sums
const CALLS: Record<string, [number, number, (v: V[]) => V]> = {
  min: [1, 9, v => Math.min(...v.map(num))], max: [1, 9, v => Math.max(...v.map(num))], abs: [1, 1, v => Math.abs(num(v[0]))], floor: [1, 1, v => Math.floor(num(v[0]))], ceil: [1, 1, v => Math.ceil(num(v[0]))], round: [1, 1, v => Math.floor(num(v[0]) + 0.5)],
  sqrt: [1, 1, v => Math.sqrt(Math.max(0, num(v[0])))], sin: [1, 1, v => Math.sin(num(v[0]))], cos: [1, 1, v => Math.cos(num(v[0]))], pow: [2, 2, v => { const p = num(v[0]) ** num(v[1]); return Number.isFinite(p) ? p : 0; }], mod: [2, 2, v => { const a = num(v[0]), b = num(v[1]); return b === 0 ? 0 : a - b * Math.floor(a / b); }],
  rand: [1, 1, v => { const x = Math.sin(num(v[0]) * 12.9898 + 4.1414) * 43758.547; return x - Math.floor(x); }], num: [1, 1, v => num(v[0])], len: [1, 1, v => Array.isArray(v[0]) ? v[0].length : typeof v[0] === 'object' ? Object.keys(v[0]).length : [...text(v[0])].length],
  pad: [2, 2, v => text(v[0]).padStart(whole(v[1], 20), '0')], fixed: [2, 2, v => num(v[0]).toFixed(whole(v[1], 6))], upper: [1, 1, v => text(v[0]).toUpperCase()], lower: [1, 1, v => text(v[0]).toLowerCase()],
  has: [2, 2, v => +(typeof v[0] === 'object' ? list(v[0]).some(x => text(from(x)) === text(v[1])) : text(v[0]).includes(text(v[1])))], word: [2, 2, v => (text(v[0]).split(',')[whole(v[1])] ?? '').trim()], part: [3, 3, v => [...text(v[0])].slice(whole(v[1]), whole(v[1]) + whole(v[2])).join('')],
  clock: [1, 1, v => clock(num(v[0]))], days: [2, 2, v => { const a = days(text(v[0])), b = days(text(v[1])); return a === null || b === null ? 0 : b - a; }], put: [3, 3, v => { const l = [...list(v[0])], n = whole(v[1]); if (n < 366) { while (l.length <= n) l.push(0); l[n] = v[2]; } return l; }], group: [1, 1, v => group(text(v[0]))],
};
const same = (a: V, b: V) => typeof a === 'number' && typeof b === 'number' ? num(a) === num(b) : text(a) === text(b);
const OPS: [string, number, (a: V, b: V) => V][] = [
  ['||', 1, () => 0], ['&&', 2, () => 0], ['==', 3, (a, b) => +same(a, b)], ['!=', 3, (a, b) => +!same(a, b)], ['<=', 4, (a, b) => +(num(a) <= num(b))], ['>=', 4, (a, b) => +(num(a) >= num(b))], ['<', 4, (a, b) => +(num(a) < num(b))], ['>', 4, (a, b) => +(num(a) > num(b))],
  ['+', 5, (a, b) => typeof a === 'number' && typeof b === 'number' ? num(a) + num(b) : text(a) + text(b)], ['-', 5, (a, b) => num(a) - num(b)], ['*', 6, (a, b) => num(a) * num(b)], ['/', 6, (a, b) => num(b) === 0 ? 0 : num(a) / num(b)], ['%', 6, (a, b) => num(b) === 0 ? 0 : num(a) % num(b)],
];
const TIMES = ['year', 'month', 'day', 'weekday', 'hour', 'minute', 'second', 'now', 'today', 't', 'i'];
const is = (v: V): E => ({ f: () => v, names: [], fixed: text(v) });
const name = (n: string): E => ({ names: [n], f: e => { const v = e.vars.get(n); if (v !== undefined) return v; const w = e.now; switch (n) { case 'i': return e.i; case 'now': return w.epoch; case 'today': return `${String(w.year).padStart(4, '0')}-${two(w.month)}-${two(w.day)}`; default: return TIMES.includes(n) ? w[n as 't'] : ''; } } });

export function sum(s: string): E {
  let i = 0, deep = 0; const no = (m: string): never => { throw new Error(m); };
  const skip = () => { while (i < s.length && /\s/.test(s[i])) i++; }, eat = (t: string) => { skip(); const y = s.startsWith(t, i); if (y) i += t.length; return y; }, need = (t: string) => { if (!eat(t)) no(`\`${s}\` needs a \`${t}\``); };
  const word = () => { skip(); const m = /^[A-Za-z_][A-Za-z0-9_]*/.exec(s.slice(i)); if (m) i += m[0].length; return m?.[0]; };
  const all = (): E => { if (++deep > 40) no(`\`${s}\` is nested too deeply`); const a = some(0); let r = a; if (eat('?')) { const b = all(); need(':'); const c = all(); r = { f: e => yes(a.f(e)) ? b.f(e) : c.f(e), names: [...a.names, ...b.names, ...c.names] }; } deep--; return r; };
  const some = (least: number): E => {
    let a = one();
    for (;;) { skip(); const o = OPS.find(o => s.startsWith(o[0], i)); if (!o || o[1] <= least) return a; i += o[0].length; const l = a, b = some(o[1]), names = [...l.names, ...b.names]; a = { names, f: o[0] === '||' ? e => { const v = l.f(e); return yes(v) ? v : b.f(e); } : o[0] === '&&' ? e => { const v = l.f(e); return yes(v) ? b.f(e) : v; } : e => o[2](l.f(e), b.f(e)) }; }
  };
  const one = (): E => {
    if (++deep > 40) no(`\`${s}\` is nested too deeply`); skip(); const c = s[i]; if (c === undefined) no(`\`${s}\` stops too early`); let a: E, n: string | undefined;
    if (eat('!')) { const b = one(); a = { f: e => +!yes(b.f(e)), names: b.names }; } else if (eat('-')) { const b = one(); a = { f: e => 0 - num(b.f(e)), names: b.names }; } else if (eat('(')) { a = all(); need(')'); }
    else if (c === "'" || c === '"') { const q = s.indexOf(c, i + 1); if (q < 0) no(`\`${s}\` has an open quote`); a = is(s.slice(i + 1, q)); i = q + 1; }
    else if (/[0-9.]/.test(c)) { const d = /^[0-9.]+/.exec(s.slice(i))![0]; i += d.length; if (!/^(\d+\.?\d*|\.\d+)$/.test(d)) no(`\`${d}\` is not a number`); a = is(Number(d)); }
    else if ((n = word())) {
      if (!eat('(')) a = name(n); else {
        if (!Object.hasOwn(CALLS, n)) no(`there is no function \`${n}\``); const [lo, hi, f] = CALLS[n], v: E[] = []; if (!eat(')')) for (;;) { v.push(all()); if (eat(')')) break; need(','); }
        if (v.length < lo || v.length > hi) no(`\`${n}\` takes ${lo === hi ? lo : `${lo} to ${hi}`} values`); a = { f: e => f(v.map(x => x.f(e))), names: v.flatMap(x => x.names) };
      }
    } else return no(`\`${s}\` has a \`${c}\` that makes no sense there`);
    for (;;) { const l: E = a; if (eat('[')) { const k = all(); need(']'); a = { f: e => at(l.f(e), k.f(e)), names: [...l.names, ...k.names] }; } else if (s[i] === '.') { i++; const k = word() ?? no(`\`${s}\` has a lost dot`); a = { f: e => at(l.f(e), k), names: l.names }; } else break; }
    deep--; return a;
  };
  const e = all(); skip(); if (i < s.length) no(`\`${s}\` does not end where it should, at \`${s.slice(i)}\``); return e;
}
/** Words with sums in curly brackets: `{left} of 8 glasses`. */
export function words(s: string): E {
  const p: E[] = []; let r = s; for (let a; (a = r.indexOf('{')) >= 0;) { if (a) p.push(is(r.slice(0, a))); const b = r.indexOf('}', a); if (b < 0) throw new Error(`\`${s}\` has a bracket that stays open`); p.push(sum(r.slice(a + 1, b))); r = r.slice(b + 1); }
  if (r) p.push(is(r)); return p.length === 1 ? p[0] : { f: e => p.map(x => text(x.f(e))).join(''), names: p.flatMap(x => x.names), ...(p.length ? {} : { fixed: '' }) };
}

// ---------------------------------------------------------------- the file
const NEED: Record<string, string[]> = { text: ['x', 'y', 'text'], box: ['x', 'y', 'w', 'h'], dot: ['x', 'y', 'r'], ring: ['x', 'y', 'r', 'value'], bar: ['x', 'y', 'w', 'value'], line: ['x', 'y', 'x2', 'y2'], icon: ['x', 'y', 'icon'], pebble: ['x', 'y'], pixels: ['x', 'y', 'rows'], input: ['x', 'y', 'w', 'keep'] };
const NUMS = ['x', 'y', 'w', 'h', 'r', 'x2', 'y2', 'size', 'round', 'thick', 'value', 'fade', 'when', 'each', 'cell'], TEXTS = ['text', 'colour', 'back', 'icon', 'move', 'font', 'align', 'say', 'hint', 'keep'];
const COLOURS: Record<string, string> = { foam: '#F4F8F1', mist: '#9DB3A9', gold: '#E2AE2E', orange: '#FF5A1F', mint: '#7FD6A8', coral: '#FF8C66', dark: '#0C1F1A', slate: '#141C1A', line: '#202B28', clear: 'transparent' };
export type Tap = { set: [string, E][]; open?: E; copy?: E; timer?: E };
type El = { is: string; p: Map<string, E>; tap?: Tap; rows: string[]; dyes: [string, E][] };
export type Widget = { id: string; name: string; about: string; by: string; kind: string; icon: string; keep: Vars; fetch: { name: string; host: string }[]; sample: Vars; lets: [string, E][]; show: El[]; moves: boolean; ticks: boolean; poses: boolean; source: string };
type Obj = Record<string, unknown>;
const thing = (v: unknown): v is Obj => typeof v === 'object' && v !== null && !Array.isArray(v);
function tell<T>(where: string, f: () => T): T { try { return f(); } catch (e) { throw new Error(`${where}: ${(e as Error).message}`); } }
const number = (v: unknown) => { if (typeof v === 'number' || typeof v === 'boolean') return is(from(v)); if (typeof v === 'string') return sum(v); throw new Error('a number or a sum is missing'); };
const wording = (v: unknown) => { if (typeof v === 'string') return words(v); if (typeof v === 'number') return is(v); throw new Error('some text is missing'); };
const tint = (v: unknown) => { if (typeof v === 'string' && !v.includes('{') && !Object.hasOwn(COLOURS, v.trim()) && !/^#[0-9a-f]{6}$/i.test(v)) throw new Error(`there is no colour \`${v}\`. Use ${Object.keys(COLOURS).join(', ')} or one like #7FD6A8`); return wording(v); };
function element(o: unknown): El {
  if (!thing(o)) throw new Error('it has to be an object'); const kind = String(o.is ?? ''); if (!Object.hasOwn(NEED, kind)) throw new Error(`\`is\` has to be one of ${Object.keys(NEED).join(', ')}`); for (const k of NEED[kind]) if (!Object.hasOwn(o, k)) throw new Error(`a ${kind} needs \`${k}\``);
  const e: El = { is: kind, p: new Map(), rows: [], dyes: [] };
  for (const [k, v] of Object.entries(o)) {
    if (k === 'is') continue;
    if (NUMS.includes(k)) e.p.set(k, tell(k, () => number(v))); else if (TEXTS.includes(k)) e.p.set(k, k === 'keep' ? is(from(v)) : tell(k, () => k === 'colour' || k === 'back' ? tint(v) : wording(v)));
    else if (k === 'rows') { if (!Array.isArray(v)) throw new Error('`rows` is a list of words'); e.rows = v.slice(0, 40).map(r => [...String(r)].slice(0, 64).join('')); } else if (k === 'dyes') { if (!thing(v)) throw new Error('`dyes` is an object'); e.dyes = Object.entries(v).map(([c, d]) => [[...c][0], tint(d)]); }
    else if (k === 'tap') {
      if (!thing(v)) throw new Error('`tap` is an object'); const t: Tap = { set: [] }; e.tap = t;
      for (const [q, x] of Object.entries(v)) {
        if (q === 'set') { if (!thing(x)) throw new Error('`set` is an object'); t.set = Object.entries(x).map(([n, y]) => [n, tell(n, () => number(y))]); }
        else if (q === 'open') { if (typeof x !== 'string' || !x.startsWith('https://')) throw new Error('`open` has to start with https://'); t.open = wording(x); } else if (q === 'copy' || q === 'timer') t[q] = wording(x); else throw new Error(`a tap cannot \`${q}\``);
      }
    } else throw new Error(`a ${kind} has no \`${k}\``);
  } return e;
}
/** Reads a widget, or throws an error that says in plain words what is wrong with it. */
export function read(o: unknown): Widget {
  if (!thing(o)) throw new Error('A widget is a JSON object.'); if (o.kelp !== 1) throw new Error('It has to say "kelp": 1.'); for (const k of Object.keys(o)) if (!['kelp', 'id', 'name', 'about', 'by', 'kind', 'icon', 'keep', 'fetch', 'sample', 'let', 'show'].includes(k)) throw new Error(`There is no \`${k}\` in a widget.`);
  const str = (k: string, n: number) => typeof o[k] === 'string' ? short(o[k], n) : '', title = str('name', 28); if (!title) throw new Error('It needs a `name`.');
  const id = (str('id', 40) || title).toLowerCase().replace(/[^a-z0-9]/gu, '-').replace(/^-+|-+$/g, ''); if (!id) throw new Error('The `id` needs letters or numbers.');
  const map = (k: string): Obj => { const m = o[k]; if (m === undefined) return {}; if (!thing(m)) throw new Error(`\`${k}\` has to be an object.`); return m; }, named = (k: string) => { if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(k) || TIMES.includes(k)) throw new Error(`\`${k}\` cannot be used as a name.`); };
  const keep: Vars = new Map(Object.entries(map('keep')).map(([k, v]) => { named(k); return [k, from(v)]; })), sample: Vars = new Map(Object.entries(map('sample')).map(([k, v]) => [k, from(v)])), urls: E[] = [];
  const fetch = Object.entries(map('fetch')).map(([k, f]) => {
    named(k); const url = thing(f) ? f.url : undefined; if (typeof url !== 'string') throw new Error(`\`${k}\` needs a \`url\`.`); if (!url.startsWith('https://')) throw new Error(`\`${k}\` has to use https.`);
    const host = url.slice(8).split(/[/?#]/)[0]; if (/[{@:]/.test(host) || !/^.+\.[a-z]{2,}$/i.test(host)) throw new Error(`\`${k}\` needs a plain web address.`); urls.push(words(url)); return { name: k, host: host.toLowerCase() };
  }); if (fetch.length > 4) throw new Error('A widget can ask at most 4 addresses.');
  const pair = '`let` is a list of pairs, such as ["left", "8 - glasses"].'; if (o.let !== undefined && !Array.isArray(o.let)) throw new Error(pair);
  const lets = ((o.let ?? []) as unknown[]).map((p): [string, E] => { if (!Array.isArray(p) || typeof p[0] !== 'string' || p.length < 2) throw new Error(pair); named(p[0]); return [p[0], tell(p[0], () => number(p[1]))]; });
  if (!Array.isArray(o.show)) throw new Error('It needs a `show` list.'); if (!o.show.length || o.show.length > 200) throw new Error('`show` needs 1 to 200 things.'); const show = o.show.map((e, i) => tell(`Thing ${i + 1} in \`show\``, () => element(e)));
  // Every name in it has to mean something.
  const used = [...urls, ...lets.map(l => l[1]), ...show.flatMap(s => [...s.p.values(), ...s.dyes.map(d => d[1]), ...(s.tap ? [...s.tap.set.map(x => x[1]), s.tap.open, s.tap.copy, s.tap.timer] : [])])], seen = new Set(used.flatMap(e => e?.names ?? []));
  for (const s of show) for (const k of [...(s.tap?.set.map(x => x[0]) ?? []), ...(s.p.has('keep') ? [s.p.get('keep')!.fixed ?? ''] : [])]) if (!keep.has(k)) throw new Error(`\`${k}\` has to be in \`keep\` before it can change.`);
  for (const n of seen) if (!TIMES.includes(n) && !keep.has(n) && !lets.some(l => l[0] === n) && !fetch.some(f => f.name === n)) throw new Error(`Nothing is called \`${n}\`.`);
  return { id, name: title, about: str('about', 120), by: str('by', 40), kind: str('kind', 20), icon: str('icon', 30) || 'star', keep, fetch, sample, lets, show, moves: seen.has('t'), ticks: seen.has('second') || seen.has('now'), poses: show.some(s => s.is === 'pebble'), source: JSON.stringify(o, null, 2) };
}
/** The first widget in a file or an answer that may have words or a code block around it. */
export function find(s: string): Widget {
  if (s.length > 65536) throw new Error('The file is larger than 64 KB.'); const a = s.indexOf('{'); if (a < 0) throw new Error('There is no widget in it.');
  let deep = 0, quoted = false, end = s.length; for (let i = a; i < s.length; i++) { const c = s[i]; if (quoted) { if (c === '\\') i++; else if (c === '"') quoted = false; } else if (c === '"') quoted = true; else if (c === '{') deep++; else if (c === '}' && !--deep) { end = i + 1; break; } }
  let v: unknown; try { v = JSON.parse(s.slice(a, end)); } catch (e) { throw new Error('This is not valid JSON: ' + (e as Error).message); } return read(v);
}
/** All the names and what they stand for right now. */
export function vars(w: Widget, kept: Vars, now: Now): Vars { const v: Vars = new Map(w.keep); for (const [k, x] of kept) if (v.has(k)) v.set(k, x); for (const f of w.fetch) v.set(f.name, w.sample.get(f.name) ?? ''); for (const [k, e] of w.lets) v.set(k, e.f({ vars: v, now, i: 0 })); return v; }
export const clockNow = (t: number): Now => { const d = new Date(); return { year: d.getFullYear(), month: d.getMonth() + 1, day: d.getDate(), weekday: d.getDay(), hour: d.getHours(), minute: d.getMinutes(), second: d.getSeconds(), epoch: d.getTime() / 1000, t }; };
/** What a click does. */
export const act = (t: Tap, v: Vars, now: Now, i: number) => { const e = { vars: v, now, i }, say = (x?: E) => x && text(x.f(e)); return { set: t.set.map(([k, x]) => [k, x.f(e)] as [string, V]), open: say(t.open), copy: say(t.copy), timer: say(t.timer) }; };

// ---------------------------------------------------------------- pictures
/** Something that can be clicked or typed in. */
export type Hit = { key: string; x: number; y: number; w: number; h: number; r: number; say: string; tap?: Tap; i: number; keep?: string; value: string; hint: string };
export type Draw = { live: boolean; /** The thing under the pointer and the one that is held down. */ over?: string; down?: string; icon: (name: string) => Path2D | undefined; ease: (key: string, v: number) => number; pebble: (g: CanvasRenderingContext2D, move: string, x: number, y: number, size: number, t: number) => void };
const paint = (c: string) => { const s = c.trim(); return Object.hasOwn(COLOURS, s) ? COLOURS[s] : /^#[0-9a-f]{6}$/i.test(s) ? s : COLOURS.foam; };
const FONTS: Record<string, string> = { text: '500 $ "Hanken Grotesk"', bold: '700 $ "Hanken Grotesk"', sign: '800 $ "National Park"', time: '500 $ "Martian Mono"' }, GRAIN = [0.15, 0.65, 0.4, 0.9];
const clamp = (x: number, a = 0, b = 1) => Math.max(a, Math.min(b, x));
export function draw(g: CanvasRenderingContext2D, w: Widget, v: Vars, now: Now, o: Draw): Hit[] {
  const hits: Hit[] = [], fill = (x: number, y: number, a: number, b: number, r: number, c: string) => { g.fillStyle = c; g.beginPath(); g.roundRect(x, y, a, b, r); g.fill(); };
  w.show.forEach((s, n) => {
    const times = s.p.has('each') ? Math.trunc(clamp(num(s.p.get('each')!.f({ vars: v, now, i: 0 })), 0, 200)) : 1;
    for (let i = 0; i < times; i++) {
      const e = { vars: v, now, i }, f = (k: string, or: number) => s.p.has(k) ? clamp(num(s.p.get(k)!.f(e)), -1e5, 1e5) : or, t = (k: string, or: string) => s.p.has(k) ? text(s.p.get(k)!.f(e)) : or; if (s.p.has('when') && !yes(s.p.get('when')!.f(e))) continue;
      const key = n + ':' + i, x = f('x', 0), y = f('y', 0), c = paint(t('colour', 'foam')), back = paint(t('back', 'line')), r = clamp(f('r', 8), 0, 400), font = Object.hasOwn(FONTS, t('font', 'text')) ? t('font', 'text') : 'text', align = t('align', 'left'), cell = f('cell', s.is === 'bar' ? 0 : 6); let size = f('size', s.is === 'pebble' ? 1 : 14), line = '', wide = 0;
      if (s.is === 'text') {
        size = clamp(size, 6, 120); g.font = FONTS[font].replace('$', size + 'px'); g.letterSpacing = font === 'time' && size > 24 ? -0.05 * size + 'px' : '0px'; line = short(t('text', ''), 200); wide = g.measureText(line).width; const most = f('w', 0);
        if (most > 0 && wide > most) { const l = [...line]; while (l.length && g.measureText(l.join('') + '…').width > most) l.pop(); line = l.join('').trimEnd() + '…'; wide = g.measureText(line).width; }
      } else size = s.is === 'pebble' ? clamp(size, 0.4, 1.8) : clamp(size, 2, 200);
      const left = align === 'right' ? x - wide : align === 'centre' || align === 'center' ? x - wide / 2 : x;
      const [bx, by, bw, bh]: [number, number, number, number] = s.is === 'box' ? [x, y, f('w', 0), f('h', 0)] : s.is === 'bar' ? [x, y, f('w', 0), f('h', 10)] : s.is === 'dot' || s.is === 'ring' ? [x - r, y - r, r * 2, r * 2] : s.is === 'icon' ? [x - size / 2, y - size / 2, size, size] : s.is === 'pebble' ? [x - 40 * size, y - 86 * size, 80 * size, 86 * size]
        : s.is === 'pixels' ? [x, y, Math.max(0, ...s.rows.map(q => q.length)) * cell, s.rows.length * cell] : s.is === 'text' ? [left - 4, y - size * 0.8, wide + 8, size * 1.6] : s.is === 'input' ? [x, y, clamp(f('w', 120), 30, 640), 34] : [x, y, 0, 0];
      const value = s.is === 'input' ? text(v.get(s.p.get('keep')!.fixed ?? '') ?? '') : '', hint = t('hint', '');
      if (o.live && (s.tap || s.is === 'input')) hits.push({ key, x: bx, y: by, w: bw, h: bh, r: s.is === 'dot' || s.is === 'ring' ? r : clamp(f('round', 6), 0, Math.min(bw, bh) / 2), say: t('say', '') || line || hint || w.name, tap: s.tap, i, keep: s.is === 'input' ? s.p.get('keep')!.fixed : undefined, value, hint });
      const over = s.tap && o.live ? o.ease(key + 'o', +(o.over === key)) : 0, push = s.tap && o.live ? o.ease(key + 'p', o.down === key ? 0.94 : 1) : 1; g.save(); g.globalAlpha = clamp(f('fade', 1)); g.lineCap = 'round'; if (push !== 1) { const a = bx + bw / 2, b = by + bh / 2; g.translate(a, b); g.scale(push, push); g.translate(-a, -b); }
      const light = (more: number, shape: () => void) => { if (over > 0.01) { const a = g.globalAlpha; g.globalAlpha = a * more * over; shape(); g.globalAlpha = a; } };
      if (s.is === 'text') { const m = g.measureText('x'), go = (k: string) => { g.fillStyle = k; g.fillText(line, left, y + (m.fontBoundingBoxAscent - m.fontBoundingBoxDescent) / 2); }; go(c); light(0.4, () => go(COLOURS.foam)); }
      else if (s.is === 'box') { const q = clamp(f('round', 0), 0, Math.min(bw, bh) / 2), k = f('thick', 0); if (bw > 0 && bh > 0) { if (k > 0) { g.strokeStyle = c; g.lineWidth = k; g.beginPath(); g.roundRect(x + k / 2, y + k / 2, Math.max(0, bw - k), Math.max(0, bh - k), q); g.stroke(); } else fill(x, y, bw, bh, q, c); light(0.1, () => fill(x, y, bw, bh, q, COLOURS.foam)); } }
      else if (s.is === 'dot') { fill(bx, by, bw, bh, r, c); light(0.3, () => fill(bx, by, bw, bh, r, COLOURS.foam)); }
      else if (s.is === 'ring') { const u = clamp(f('value', 0)), q = w.moves ? u : o.ease(key + 'v', u); g.lineWidth = clamp(f('thick', 6), 0.5, 60); g.strokeStyle = back; g.beginPath(); g.arc(x, y, r, 0, 7); g.stroke(); if (q > 0.001) { g.strokeStyle = c; g.beginPath(); g.arc(x, y, r, -Math.PI / 2, Math.PI * (2 * q - 0.5)); g.stroke(); } }
      else if (s.is === 'bar') {
        const a = Math.max(1, bw), b = Math.max(1, bh), u = clamp(f('value', 0)), q = w.moves ? u : o.ease(key + 'v', u);
        if (cell >= 2) { const k = Math.min(40, cell), step = k + Math.max(1, k * 0.22), cols = Math.max(1, Math.floor((a + step - k) / step)), rows = Math.max(1, Math.floor((b + step - k) / step)), full = q * cols; for (let p = 0; p < cols; p++) for (let j = 0; j < rows; j++) fill(x + p * step, y + j * step, k, k, Math.min(2, k * 0.2), p + GRAIN[(j * 3 + p * 2) % 4] * (rows > 1 ? 1 : 0.1) < full - (rows > 1 ? 0 : 0.4) ? c : back); }
        else { fill(x, y, a, b, b / 2, back); if (q > 0) fill(x, y, Math.max(b, a * q), b, b / 2, c); }
      } else if (s.is === 'line') { g.strokeStyle = c; g.lineWidth = clamp(f('thick', 2), 0.3, 40); g.beginPath(); g.moveTo(x, y); g.lineTo(f('x2', 0), f('y2', 0)); g.stroke(); }
      else if (s.is === 'icon') { const p = o.icon(t('icon', 'star')); if (p) { g.translate(x - size / 2, y - size / 2); g.scale(size / 1000, size / 1000); g.fillStyle = c; g.fill(p); light(0.4, () => { g.fillStyle = COLOURS.foam; g.fill(p); }); } }
      else if (s.is === 'pixels') { const k = clamp(cell, 1, 60); s.rows.forEach((row, j) => [...row].forEach((ch, q) => { const d = s.dyes.find(d => d[0] === ch); if (d) { g.fillStyle = paint(text(d[1].f(e))); g.fillRect(x + q * k, y + j * k, k + 0.15, k + 0.15); } })); }
      else if (s.is === 'pebble') o.pebble(g, t('move', 'idle'), x, y, size, now.t);
      else if (s.is === 'input' && !o.live) { fill(bx, by, bw, bh, 11, COLOURS.line); g.font = FONTS.text.replace('$', '13.5px'); g.letterSpacing = '0px'; g.fillStyle = value ? COLOURS.foam : COLOURS.mist; g.fillText(short(value || hint, Math.max(4, Math.floor(bw / 8))), x + 12, y + 22); }
      g.restore();
    }
  }); return hits;
}
