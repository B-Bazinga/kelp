// Works out the sums of widgets/sums.json and reads the whole library, the way the page does it. `cargo test` does the same with the app's own code.
import { readFileSync } from 'node:fs';
import { find, read, sum, text, vars } from './src/widget.ts';
const json = p => JSON.parse(readFileSync(new URL(p, import.meta.url), 'utf8')), now = { year: 2026, month: 12, day: 17, weekday: 4, hour: 9, minute: 5, second: 0, epoch: 1.8e9, t: 0 }, v = new Map([['n', 3], ['w', 'tea,milk , sugar'], ['d', { a: [1, { b: 'deep' }], EUR: 0.5 }]]); let bad = 0;
const ok = (what, is, want) => { if (is !== want) { bad++; console.log(`${what} is ${JSON.stringify(is)} and not ${JSON.stringify(want)}`); } }, fails = f => { try { f(); return false; } catch { return true; } };
const sums = json('../widgets/sums.json'), all = json('../widgets/index.json'), icons = json('./src/widget-icons.json');
for (const [s, want] of sums) ok(s, text(sum(s).f({ vars: v, now, i: 2 })), want);
for (const s of ['1 +', '(1', 'what(1)', "'open", '1 2', 'min()', '$', 'constructor(1)', '('.repeat(90)]) ok(s + ' fails', fails(() => sum(s)), true);
for (const w of all) { const r = read(w); vars(r, new Map(), now); ok(w.name + ' has an example', r.fetch.every(f => r.sample.has(f.name)), true); ok('icon ' + w.icon, w.icon in icons, true); }
ok('found in a chat answer', find('Here:\n```json\n' + JSON.stringify(all[0]) + '\n``` {x}').id, all[0].id); ok('a colour that does not exist fails', fails(() => read({ kelp: 1, name: 'A', show: [{ is: 'dot', x: 1, y: 1, r: 1, colour: 'kelp' }] })), true);
console.log(`${sums.length} sums and ${all.length} widgets, ${bad} wrong`); process.exit(bad ? 1 : 0);
