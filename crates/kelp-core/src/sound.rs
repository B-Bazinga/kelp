//! Sound levels for the visualizers: a small FFT, and bands from 45 Hz to 9 kHz.
use std::f32::consts::PI;
pub const SIZE: usize = 2048;
pub const BANDS: usize = 40;

/// In-place radix-2 FFT. Lengths must match and be a power of two.
pub fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len(); assert!(n.is_power_of_two() && im.len() == n);
    let bits = n.trailing_zeros();
    for i in 0..n { let j = i.reverse_bits() >> (usize::BITS - bits); if j > i { re.swap(i, j); im.swap(i, j); } }
    let mut len = 2;
    while len <= n {
        let (s, c) = (-2.0 * PI / len as f32).sin_cos();
        for at in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let (a, b) = (at + k, at + k + len / 2);
                let (tr, ti) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                re[b] = re[a] - tr; im[b] = im[a] - ti; re[a] += tr; im[a] += ti;
                let w = wr * c - wi * s; wi = wr * s + wi * c; wr = w;
            }
        }
        len <<= 1;
    }
}

/// Keeps the last window of sound and turns it into smoothed bands, each 0 to 1.
pub struct Meter { ring: Vec<f32>, at: usize, level: f32, pub bands: [f32; BANDS] }
impl Default for Meter { fn default() -> Self { Meter { ring: vec![0.0; SIZE], at: 0, level: 0.05, bands: [0.0; BANDS] } } }
impl Meter {
    pub fn push(&mut self, x: f32) { self.ring[self.at] = x; self.at = (self.at + 1) % SIZE; }
    pub fn read(&mut self, rate: f32, dt: f32) -> &[f32; BANDS] {
        let mut re: Vec<f32> = (0..SIZE).map(|i| self.ring[(self.at + i) % SIZE] * (0.5 - 0.5 * (2.0 * PI * i as f32 / SIZE as f32).cos())).collect();
        let mut im = vec![0.0; SIZE]; fft(&mut re, &mut im);
        let per = rate / SIZE as f32; let mut raw = [0.0f32; BANDS];
        for (i, r) in raw.iter_mut().enumerate() {
            let f = |k: f32| 45.0 * 200f32.powf(k / BANDS as f32);
            let (a, b) = ((f(i as f32) / per) as usize, (f(i as f32 + 1.0) / per).ceil() as usize);
            for k in a..=b.min(SIZE / 2 - 1) { *r = r.max((re[k] * re[k] + im[k] * im[k]).sqrt() * 4.0 / SIZE as f32); }
            *r *= 0.6 + 2.2 * i as f32 / BANDS as f32; // high bands carry less energy
        }
        // Quiet and loud music should both fill the ring, so follow the recent loudness slowly.
        let top = raw.iter().cloned().fold(0.0, f32::max);
        self.level += (top - self.level) * (dt * if top > self.level { 6.0 } else { 0.25 }).min(1.0);
        let gain = 0.95 / self.level.max(0.004);
        for (b, r) in self.bands.iter_mut().zip(raw) { let v = (r * gain).min(1.0).powf(0.8); *b += (v - *b) * (dt * if v > *b { 32.0 } else { 9.0 }).min(1.0); }
        &self.bands
    }
    pub fn fade(&mut self, dt: f32) { for b in &mut self.bands { *b *= (1.0 - dt * 6.0).max(0.0); if *b < 0.002 { *b = 0.0; } } }
}

/// A soft three-note chime as a WAV file, made here so nothing has to be licensed.
pub fn chime() -> Vec<u8> {
    let rate = 44_100u32; let n = (rate as f32 * 1.9) as usize; let mut pcm = Vec::with_capacity(n * 2);
    for i in 0..n {
        let t = i as f32 / rate as f32; let mut v = 0.0;
        for (at, hz) in [(0.0, 659.25), (0.16, 783.99), (0.34, 1046.5)] {
            let u = t - at;
            if u > 0.0 { v += ((2.0 * PI * hz * u).sin() + 0.28 * (4.0 * PI * hz * u).sin()) * (-u * 3.4).exp() * (u * 220.0).min(1.0) * 0.2; }
        }
        pcm.extend_from_slice(&((v.clamp(-1.0, 1.0) * 30_000.0) as i16).to_le_bytes());
    }
    let le = |x: u32| x.to_le_bytes(); let mut w = Vec::with_capacity(pcm.len() + 44);
    w.extend(b"RIFF"); w.extend(le(36 + pcm.len() as u32)); w.extend(b"WAVEfmt "); w.extend(le(16)); w.extend([1, 0, 1, 0]); w.extend(le(rate)); w.extend(le(rate * 2)); w.extend([2, 0, 16, 0]);
    w.extend(b"data"); w.extend(le(pcm.len() as u32)); w.extend(pcm); w
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hears_a_tone_in_the_right_band() {
        for hz in [100.0f32, 1000.0, 5000.0] {
            let mut m = Meter::default();
            for i in 0..SIZE * 2 { m.push((2.0 * PI * hz * i as f32 / 48_000.0).sin() * 0.2); }
            for _ in 0..30 { m.read(48_000.0, 0.016); }
            let top = (0..BANDS).max_by(|a, b| m.bands[*a].total_cmp(&m.bands[*b])).unwrap(); let want = (hz / 45.0).ln() / 200f32.ln() * BANDS as f32;
            assert!((top as f32 - want).abs() < 2.5, "{hz}: {top} {want}"); assert!(m.bands[top] > 0.5);
        }
    }
    #[test]
    fn silence_is_flat() { let mut m = Meter::default(); m.read(48_000.0, 0.016); assert!(m.bands.iter().all(|b| *b == 0.0)); }
    #[test]
    fn chime_is_a_wav() { let w = chime(); assert_eq!(&w[..4], b"RIFF"); assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8); }
}
