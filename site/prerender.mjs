// Puts the finished markup into each page, so it can be read before any script has run, and asks for the first pictures early.
import { existsSync, copyFileSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { docs, home } from './node_modules/.ssr/server.js';

const files = readdirSync('dist/assets'), find = n => files.find(f => f.startsWith(n + '-') && !/\.(js|css)$/.test(f));
const unit = `<script>(function(){var d=devicePixelRatio||1,w=document.documentElement.clientWidth||innerWidth,p=Math.max(Math.round(1.7*d),Math.round(w*d/480))/d,s=document.documentElement.style;s.setProperty('--px',p+'px');s.setProperty('--op',Math.max(1,Math.round(p*d*.72))/d+'px');s.setProperty('--z',Math.min(w>1500?1.12:1,(w-40)/708).toFixed(3))})()</script>`;
const early = (base, pics, fonts) => unit + pics.map(n => `\n<link rel="preload" as="image" href="${base}assets/${find(n)}">`).join('') + fonts.map(n => `\n<link rel="preload" as="font" type="font/woff2" crossorigin href="${base}assets/${find(n)}">`).join('');
for (const [file, html, base, pics] of [['dist/index.html', home(), './', ['cove_clear', 'float', 'idle_s']], ['dist/docs/index.html', docs(), '../', ['idle_s']]]) {
  const page = readFileSync(file, 'utf8'); if (!page.includes('<!--app-->')) throw new Error(file + ' has no place for the app');
  // The server build names pictures from the root of the site; each page knows how deep it sits.
  writeFileSync(file, page.replace('<!--early-->', () => early(base, pics, ['sign', 'text', 'bold'])).replace('<!--app-->', () => html.replace(/(["'(])(?:\.\/|\/)?assets\//g, `$1${base}assets/`)));
}
const setup = '../dist/KelpSetup.exe'; if (existsSync(setup)) copyFileSync(setup, 'dist/KelpSetup.exe'); else console.warn('No installer yet: run bash tooling/build.sh');
