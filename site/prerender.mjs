// Puts the finished markup into each page, so it can be read before any script has run, and asks for the first pictures early.
import { existsSync, copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { docs, home, list } from './node_modules/.ssr/server.js';

const files = readdirSync('dist/assets'), find = n => files.find(f => f.startsWith(n + '-') && !/\.(js|css)$/.test(f));
const unit = `<script>(function(){var d=devicePixelRatio||1,w=document.documentElement.clientWidth||innerWidth,p=Math.max(Math.round(.85*d),Math.round(w*d/960),1)*2/d,s=document.documentElement.style;s.setProperty('--px',p+'px');s.setProperty('--op',(p*.75).toFixed(3)+'px');s.setProperty('--z',Math.min(w>1500?1.12:1,(w-40)/708).toFixed(3))})()</script>`;
const early = (base, pics, fonts) => unit + pics.map(n => `\n<link rel="preload" as="image" href="${base}assets/${find(n)}">`).join('') + fonts.map(n => `\n<link rel="preload" as="font" type="font/woff2" crossorigin href="${base}assets/${find(n)}">`).join('');
const put = (page, html, base, pics) => page.replace('<!--early-->', () => early(base, pics, ['sign', 'text', 'bold'])).replace('<!--app-->', () => html.replace(/(["'(])(?:\.\/|\/)?assets\//g, `$1${base}assets/`));
const read = file => { const page = readFileSync(file, 'utf8'); if (!page.includes('<!--app-->')) throw new Error(file + ' has no place for the app'); return page; };
// The server build names pictures from the root of the site; each page knows how deep it sits.
writeFileSync('dist/index.html', put(read('dist/index.html'), home(), './', ['cove_clear', 'float', 'idle_s']));
const text = s => s.replace(/&/g, '&amp;').replace(/"/g, '&quot;'), plain = read('dist/docs/index.html');
for (const { id, title, lead, move } of list()) {
  const first = id === 'start', base = first ? '../' : '../../', page = plain.replace('<!--title-->', text(first ? 'How to use Kelp' : `${title} – Kelp`)).replace('<!--lead-->', text(lead)).replace('<!--page-->', id).replace('href="./icon.png"', `href="${base}icon.png"`).replace(/(["'])\.\.\//g, `$1${base}`);
  mkdirSync(first ? 'dist/docs' : `dist/docs/${id}`, { recursive: true }); writeFileSync(first ? 'dist/docs/index.html' : `dist/docs/${id}/index.html`, put(page, docs(id), base, ['idle_s', move]));
}
const setup = '../dist/KelpSetup.exe'; if (existsSync(setup)) copyFileSync(setup, 'dist/KelpSetup.exe'); else console.warn('No installer yet: run bash tooling/build.sh');
