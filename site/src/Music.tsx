import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { art, clamp, loaded, Spring, useTick, view } from './engine';
import { Icon } from './Icon';
import { Bar, Island } from './Island';
import { live } from './live';
import { Otter } from './Otter';
import * as Sound from './sound.js';
import { H, Stage, W, type Theme } from './stage';
import * as Tube from './tube';
import { SONG } from './tube';

// The first is a real song, played by YouTube itself. The others are made up, and play a tune the page makes.
const SRC = [
  { id: 'ytm', label: 'YouTube Music', name: 'YouTube Music', icon: 'simple-icons_youtubemusic', cover: 'cover_road', title: SONG.title, by: SONG.by, at: 0, len: SONG.len, words: ['No words in this one,', 'just the orchestra'], tint: '#f4b56a', real: true },
  { id: 'spotify', label: 'Spotify', name: 'Spotify', icon: 'spotify-logo-fill', cover: 'cover_low', title: 'Low Tide', by: 'Morrow Bay', at: 102, len: 238, words: ['Let the slow water hold you', 'Morning will find us'], tint: '#a9dccb', real: false },
  { id: 'tab', label: 'A browser tab', name: 'YouTube, in your browser', icon: 'globe-bold', cover: 'cover_tab', title: 'Kelp forest, live', by: 'Bay Aquarium', at: 0, len: 0, words: ['Live streams have no end,', 'so Kelp hides the bar'], tint: '#58b79a', real: false },
  { id: 'pod', label: 'A podcast', name: 'Podcasts', icon: 'apple-podcasts-logo-fill', cover: 'cover_pod', title: 'Why otters hold hands', by: 'Small Wonders, episode 12', at: 1290, len: 2712, words: ['Podcasts get', '10 back and 30 on'], tint: '#e9d59a', real: false },
];
const THEMES: [Theme, string][] = [['sunset', 'Sunset'], ['aurora', 'Aurora'], ['reef', 'Reef'], ['rain', 'Rain']];
const time = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
const RAYS = 33;

/** Each ray is a spring: it jumps on a hit and settles with a little bounce. */
function drawRing(c: HTMLCanvasElement, bars: Spring[], level: Float32Array, dt: number, tint: string) {
  const r = 2; if (c.width !== 130 * r) { c.width = 130 * r; c.height = 236 * r; } const g = c.getContext('2d')!; g.setTransform(r, 0, 0, r, 0, 0); g.clearRect(0, 0, 130, 236); g.lineCap = 'round'; g.strokeStyle = tint; g.lineWidth = 2.4;
  bars.forEach((b, m) => { b.to = view.still ? 0.2 : level[Math.min(31, Math.round(m * 0.92))]; b.step(dt); });
  for (let i = 1 - RAYS; i < RAYS; i++) {
    const m = Math.abs(i), x = clamp(bars[m].x, 0, 1.3), e = 1 - (m / RAYS) ** 4, a = (i / RAYS) * 1.42, r0 = 79, r1 = r0 + 1 + x * 27 * e, cx = 8, cy = 131;
    g.globalAlpha = e * (0.35 + 0.65 * Math.min(1, x)); g.beginPath(); g.moveTo(cx + Math.cos(a) * r0, cy + Math.sin(a) * r0); g.lineTo(cx + Math.cos(a) * r1, cy + Math.sin(a) * r1); g.stroke();
  }
}

export function Music() {
  const desk = useRef<HTMLDivElement>(null), scene = useRef<HTMLCanvasElement>(null), amb = useRef<HTMLCanvasElement>(null), disc = useRef<HTMLDivElement>(null), fill = useRef<HTMLElement>(null), from = useRef<HTMLSpanElement>(null), ring = useRef<HTMLCanvasElement>(null), arm = useRef<SVGGElement>(null), cov = useRef<HTMLDivElement>(null);
  const [src, setSrc] = useState(0), [theme, setTheme] = useState<Theme>('sunset'), [tune, setTune] = useState(false), [heard, setHeard] = useState(false), [yt, setYt] = useState({ open: false, playing: false, failed: 0 }), [here, setHere] = useState(false), frame = useRef<HTMLDivElement>(null);
  const song = SRC[src], wide = !song.len, pod = song.id === 'pod', loud = song.real ? yt.playing : tune, moving = !heard || loud;
  useEffect(() => { setHere(true); return Tube.watch(() => setYt({ open: Tube.tube.open, playing: Tube.tube.playing, failed: Tube.tube.failed })); }, []);
  const q = useRef({ stage: null as Stage | null, want: theme, hold: 1, angle: 0, speed: 1, pos: SRC.map(s => s.at), text: '', bars: Array.from({ length: RAYS }, () => new Spring(0, 420, 0.5)), arm: new Spring(0, 60, 0.7), beat: 0, pulse: new Spring(0, 240, 0.45), touched: false });

  useEffect(() => {
    const s = q.current; s.want = theme;
    loaded('stage_' + theme, ...(theme === 'reef' ? ['fish', 'jelly'] : [])).then(() => { const made = s.want === theme && Stage.make(theme); if (made) { s.stage = made; s.hold = 1; scene.current?.classList.add('in'); } });
  }, [theme]);

  useEffect(() => { live.song = song.title; live.cover = song.cover; }, [song]);

  const touch = () => { q.current.touched = true; };
  const play = () => {
    touch(); setHeard(true);
    if (song.real) { Sound.pause(); setTune(false); if (yt.playing) Tube.pause(); else Tube.play(frame.current!); }
    else { Tube.pause(); if (tune) Sound.pause(); else Sound.play(); setTune(!tune); }
  };
  const pick = (i: number) => { if (SRC[i].real) { Sound.pause(); setTune(false); } else Tube.pause(); setSrc(i); };
  const skip = (n: number) => { touch(); const p = q.current.pos; if (pod) p[src] = clamp(p[src] + (n > 0 ? 30 : -10), 0, song.len); else if (n < 0 && p[src] > 4) { p[src] = 0; if (song.real) Tube.seek(0); } else pick((src + n + SRC.length) % SRC.length); Sound.skipBar(n); };

  useTick(desk, (dt, t) => {
    const s = q.current, on = moving && !view.still, v = Sound.bands(32, t, on), L = live.level; for (let i = 0; i < 32; i++) L[i] += (v[i] - L[i]) * Math.min(1, dt * (v[i] > L[i] ? 24 : 8));
    s.speed += ((on ? 1 : 0) - s.speed) * Math.min(1, dt * 3); s.angle = live.angle = (s.angle + dt * s.speed * 200) % 360; disc.current!.style.transform = `rotate(${s.angle.toFixed(2)}deg)`;
    // A kick pushes the cover out a little, and it springs back.
    const low = (L[0] + L[1] + L[2] + L[3]) / 4; if (low > s.beat + 0.1) s.pulse.v += 3.2 * clamp(low); s.beat += (low - s.beat) * Math.min(1, dt * 9); s.pulse.step(dt); cov.current!.style.scale = (1 + s.pulse.x * 0.14).toFixed(3);
    if (song.real) { if (yt.open) s.pos[src] = Math.min(song.len, Tube.now()); } else if (on && song.len) s.pos[src] = (s.pos[src] + dt) % song.len; const f = song.len ? s.pos[src] / song.len : 0.4;
    if (song.len) { fill.current!.style.transform = `scaleX(${f.toFixed(4)})`; const a = time(s.pos[src]); if (a !== s.text) { s.text = a; from.current!.textContent = a; } }
    s.arm.to = moving ? 20 + f * 20 : 0; s.arm.step(dt); arm.current!.setAttribute('transform', `rotate(${s.arm.x.toFixed(2)} 247 58)`);
    drawRing(ring.current!, s.bars, L, dt, song.tint);
    s.hold += dt; if (s.stage && s.hold >= 1 / 24) { s.stage.step(L, view.still ? 3 : t, view.still ? 0 : Math.min(0.1, s.hold)); s.hold = 0; scene.current!.getContext('2d')!.putImageData(s.stage.out, 0, 0); amb.current!.getContext('2d')!.putImageData(s.stage.out, 680 - W, 236 - H); }
  });

  return (
    <section id="music"><div className="desk" ref={desk}>
      <canvas ref={scene} className="scene" width={W} height={H} aria-hidden="true" />
      <div className="ledge"><Otter move={moving ? 'dance' : 'idle'} first="phones" hops /></div>
      <div className="hang fit"><Island w={680} h={236} r={32} className="now">
        <canvas ref={amb} className="amb" width={680} height={236} aria-hidden="true" /><Bar on={0} />
        <canvas ref={ring} className={wide ? 'ring off' : 'ring'} aria-hidden="true" />
        <div className={wide ? 'rec off' : 'rec'}><div ref={disc}><img src={art('disc')} alt="" /><img className="lab" src={art(song.cover)} alt="" /></div><img src={art('light')} alt="" /><i /></div>
        <svg className={wide ? 'arm off' : 'arm'} width="680" height="236" aria-hidden="true"><g ref={arm}><path className="sh" d="M249 61V141l-5 13" /><path d="M247 44V138l-5 12" /><path className="tip" d="M243.500 147l-4 10" /><path className="wt" d="M247 43v7" /></g><circle cx="247" cy="58" r="7.500" /><circle className="cap" cx="247" cy="58" r="4" /></svg>
        <div ref={cov} className={wide ? 'cov wide' : 'cov'}>{SRC.map((s, i) => <img key={s.id} className={i === src ? 'on' : ''} src={art(s.cover)} alt="" />)}</div>
        <div className="mid">
          <div className="src"><Icon n={song.icon} s={15} />{song.name}{wide && <em>Live</em>}</div><h3>{song.title}</h3><div className="by">{song.by}</div>
          <div className={wide ? 'trk off' : 'trk'}><i ref={fill} /></div><div className={wide ? 'tm off' : 'tm'}><span ref={from}>{time(song.at)}</span><span>{time(song.len)}</span></div>
          <div className="ctl">
            <button aria-label={pod ? 'Back 10 seconds' : 'Previous'} onClick={() => skip(-1)}><Icon n={pod ? 'material-symbols_replay-10-rounded' : 'skip-back-fill'} s={pod ? 25 : 20} /></button>
            <button className="pl" aria-label={loud ? 'Pause' : 'Play the song'} onClick={play}><Icon n={loud ? 'pause-fill' : 'play-fill'} s={20} /></button>
            <button aria-label={pod ? 'Forward 30 seconds' : 'Next'} onClick={() => skip(1)}><Icon n={pod ? 'material-symbols_forward-30-rounded' : 'skip-forward-fill'} s={pod ? 25 : 20} /></button>
            <button className="tool" aria-label="Next scene" onClick={() => { touch(); setTheme(THEMES[(THEMES.findIndex(x => x[0] === theme) + 1) % 4][0]); }}><Icon n="images-fill" s={18} /></button><Icon n="waves-bold" s={18} /><Icon n="speaker-high-fill" s={18} />
          </div>
        </div>
        <div className="pal"><Otter move={moving ? 'dance' : 'idle'} /></div><div className="words"><p>{song.words[0]}</p><p>{song.words[1]}</p></div>
      </Island></div>
      <div className="over">
        <h2>Skip the song,<br />not your place</h2><p className="lead">Whatever is playing, Kelp finds it. Press play and the whole scene listens.</p>
        <button className="btn go" onClick={play}><Icon n={loud ? 'pause-fill' : 'play-fill'} s={19} />{loud ? 'Pause' : 'Play the song'}</button>
        <div className="picks" role="group" aria-label="Choose a scene">{THEMES.map(([id, n]) => <button key={id} aria-pressed={theme === id} onClick={() => { touch(); setTheme(id); }}><i style={{ backgroundImage: `url(${art('stage_' + id)})` }} />{n}</button>)}</div>
        <div className="picks" role="group" aria-label="Try a source">{SRC.map((s, i) => <button key={s.id} aria-pressed={src === i} onClick={() => { touch(); pick(i); }}><Icon n={s.icon} s={18} />{s.label}</button>)}</div>
      </div>
    </div>{here && createPortal(<aside className={yt.open ? 'mini in' : 'mini'} aria-label="Now playing on YouTube" aria-hidden={!yt.open}><div className="top"><Icon n="simple-icons_youtubemusic" s={16} /><span>{SONG.full}<small>{SONG.by}</small></span><button aria-label="Stop and close the player" onClick={() => Tube.close()}><Icon n="x-bold" s={14} /></button></div><div className="frame" ref={frame} />{yt.failed > 0 && <div className="nope"><p>YouTube plays this one only on its own site.</p><a className="btn go" href={`https://music.youtube.com/watch?v=${SONG.id}`} target="_blank" rel="noreferrer noopener" onClick={() => Tube.close()}><Icon n="simple-icons_youtubemusic" s={18} />Listen on YouTube Music</a></div>}</aside>, document.body)}</section>
  );
}
