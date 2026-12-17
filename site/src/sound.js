// "Low Tide": a small looping tune made in the browser, so the demo needs no licensed music.
// Everything the visualizer draws comes from the real spectrum of this sound.
let ctx, master, analyser, bins, timer, step = 0, next = 0;
export const BPM = 76;
const hz = n => 440 * 2 ** ((n - 69) / 12);
const CHORDS = [[53, 60, 64, 69, 72], [50, 57, 60, 65, 72], [55, 58, 62, 65, 70], [48, 55, 58, 64, 70]];
const TUNE = [76, 0, 72, 0, 69, 0, 72, 74, 0, 72, 0, 69, 65, 0, 0, 0, 74, 0, 70, 0, 67, 0, 70, 72, 0, 70, 0, 67, 64, 0, 0, 0];

function note(f, at, len, vol, type = 'triangle', cut = 1800) {
  const o = ctx.createOscillator(), g = ctx.createGain(), l = ctx.createBiquadFilter();
  o.type = type; o.frequency.value = f; l.type = 'lowpass'; l.frequency.value = cut;
  g.gain.setValueAtTime(0, at); g.gain.linearRampToValueAtTime(vol, at + 0.015);
  g.gain.exponentialRampToValueAtTime(0.0008, at + len);
  o.connect(l).connect(g).connect(master); o.start(at); o.stop(at + len + 0.05);
}
function noise(at, len, vol, freq) {
  const b = ctx.createBuffer(1, ctx.sampleRate * len, ctx.sampleRate), d = b.getChannelData(0);
  for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / d.length) ** 3;
  const s = ctx.createBufferSource(), f = ctx.createBiquadFilter(), g = ctx.createGain();
  s.buffer = b; f.type = 'bandpass'; f.frequency.value = freq; f.Q.value = 0.8; g.gain.value = vol;
  s.connect(f).connect(g).connect(master); s.start(at);
}
function schedule() {
  const s16 = 60 / BPM / 4;
  while (next < ctx.currentTime + 0.2) {
    const bar = Math.floor(step / 16) % 4, s = step % 16, c = CHORDS[bar], at = next + (s % 2 ? s16 * 0.16 : 0);
    if (s === 0) c.forEach((n, i) => note(hz(n), at + i * 0.018, 2.9, 0.085, 'triangle', 1300));
    if (s === 0 || s === 7 || s === 10) note(hz(c[0] - 12), at, 0.5, 0.3, 'sine', 400);
    if (s === 0 || s === 8 || s === 11) { const o = ctx.createOscillator(), g = ctx.createGain(); o.frequency.setValueAtTime(130, at); o.frequency.exponentialRampToValueAtTime(42, at + 0.12); g.gain.setValueAtTime(0.5, at); g.gain.exponentialRampToValueAtTime(0.001, at + 0.28); o.connect(g).connect(master); o.start(at); o.stop(at + 0.3); }
    if (s === 4 || s === 12) noise(at, 0.2, 0.34, 1900);
    if (s % 2 === 0) noise(at, 0.05, 0.13, 8200);
    const t = TUNE[step % 32]; if (t) note(hz(t), at, 0.7, 0.11, 'sine', 4200);
    step++; next += s16;
  }
}
export const playing = () => !!timer;
export function play() {
  if (!ctx) {
    ctx = new AudioContext(); master = ctx.createGain(); analyser = ctx.createAnalyser();
    analyser.fftSize = 2048; analyser.smoothingTimeConstant = 0.72; bins = new Uint8Array(analyser.frequencyBinCount);
    const out = ctx.createGain(); out.gain.value = 0.55; master.connect(analyser); master.connect(out).connect(ctx.destination);
  }
  ctx.resume(); master.gain.cancelScheduledValues(0); master.gain.setTargetAtTime(1, ctx.currentTime, 0.06);
  next = ctx.currentTime + 0.05; clearInterval(timer); timer = setInterval(schedule, 60); schedule();
}
export function pause() { clearInterval(timer); timer = null; if (ctx) master.gain.setTargetAtTime(0, ctx.currentTime, 0.12); }
export function scratch(v) { if (ctx && timer && Math.abs(v) > 1) noise(ctx.currentTime, 0.05, Math.min(0.3, Math.abs(v) / 60), 500 + Math.abs(v) * 90); }
export function skipBar(n) { step = Math.max(0, (Math.floor(step / 16) + n) * 16); }

// n bands from 45 Hz to 9 kHz, each 0 to 1. With the sound off, a gentle stand-in keeps mocks alive.
export function bands(n, t, on) {
  const out = new Float32Array(n);
  if (timer) {
    analyser.getByteFrequencyData(bins); const per = ctx.sampleRate / analyser.fftSize;
    for (let i = 0; i < n; i++) {
      const a = 45 * 200 ** (i / n), b = 45 * 200 ** ((i + 1) / n); let m = 0;
      for (let k = Math.floor(a / per); k <= Math.ceil(b / per); k++) m = Math.max(m, bins[k] || 0);
      out[i] = (m / 255) ** 1.7 * (0.75 + 0.5 * i / n);
    }
  } else if (on) {
    const beat = Math.exp(-((t * BPM / 60) % 1) * 4);
    for (let i = 0; i < n; i++) out[i] = Math.max(0, (0.34 + 0.3 * Math.sin(t * 2.1 + i * 0.55) * Math.sin(t * 1.3 + i * 0.21) + beat * 0.42 * (1 - i / n)) * (1 - 0.35 * i / n));
  }
  return out;
}
