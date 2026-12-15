// Kelp's motion system. One spring solver, three named springs, always interruptible.
// The numbers match design.md, so the Rust build can copy them directly.
export const SPRING = {
  surface: { k: 380, z: 0.72 }, // opening: bobs up and over a little, like something buoyant
  settle:  { k: 520, z: 1.0 },  // closing: quick, no bounce
  nudge:   { k: 900, z: 0.6 },  // presses, drops, small reactions
  drift:   { k: 60,  z: 0.9 },  // slow things: water level, record speed, parallax
};
export const reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

export class Spring {
  constructor(x = 0, name = 'surface') { this.x = x; this.to = x; this.v = 0; this.set(name); }
  set(name) { Object.assign(this, SPRING[name]); return this; }
  aim(to, name) { if (name) this.set(name); this.to = to; return this; }
  jump(x) { this.x = this.to = x; this.v = 0; return this; }
  step(dt) {
    // Small fixed steps keep the result the same at 60, 120 and 144 Hz.
    const c = 2 * this.z * Math.sqrt(this.k);
    for (let left = Math.min(dt, 0.05); left > 0; left -= 1 / 480) {
      const h = Math.min(left, 1 / 480);
      this.v += (-this.k * (this.x - this.to) - c * this.v) * h;
      this.x += this.v * h;
    }
    if (Math.abs(this.x - this.to) < 0.002 && Math.abs(this.v) < 0.01) { this.x = this.to; this.v = 0; }
    return this.x;
  }
  get still() { return this.x === this.to && this.v === 0; }
}

// One loop for the whole page. Each job gets (dt, time).
const jobs = new Set(); let last = 0;
export function onFrame(fn) { jobs.add(fn); return () => jobs.delete(fn); }
function tick(t) {
  const dt = Math.min((t - last) / 1000 || 0.016, 0.05); last = t;
  requestAnimationFrame(tick); // first, so one failing job cannot stop the page
  for (const j of jobs) try { j(dt, t / 1000); } catch (e) { if (!j.failed) { j.failed = true; console.error(e); } }
}
requestAnimationFrame(tick);

export const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
export const mix = (a, b, t) => a + (b - a) * t;
