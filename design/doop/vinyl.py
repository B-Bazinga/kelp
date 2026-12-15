"""The record player and its three visualizers as still drawings, matching design/prototype/record.js."""
import math, random

def bands(n, seed=4):
    r = random.Random(seed); return [max(.06, (1 - i / n * .62) * (.35 + .65 * abs(math.sin(i * .9 + 1)) * r.uniform(.55, 1))) for i in range(n)]

def record():
    g = "".join(f'<circle r="{r/10}" fill="none" stroke="rgba(190,215,205,{.05 + (r * 7 % 11) / 130:.3f})" stroke-width=".55"/>' for r in range(300, 655, 12))
    gaps = "".join(f'<circle r="{r}" fill="none" stroke="#050807" stroke-width="1.8"/>' for r in (38, 48.3, 57.1))
    return f'''<svg class="rec" viewBox="-100 -100 200 200" aria-hidden="true"><circle r="68" fill="#0B0F0E" stroke="rgba(200,225,215,.28)" stroke-width=".8"/>{g}{gaps}
<path d="M0 0L-21 -64.5A68 68 0 0 1 14 -66.5ZM0 0L21 64.5A68 68 0 0 1 -14 66.5Z" fill="rgba(220,232,223,.1)"/></svg>'''

ARM = '''<svg class="arm" viewBox="-100 -100 200 200" aria-hidden="true"><g transform="translate(71 -53) rotate(120)"><path d="M-11 0H70L81 6" fill="none" stroke="#DCE8DF" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/><rect x="-19" y="-5" width="10" height="10" rx="3" fill="#9DB3A9"/><circle r="7" fill="#202B28"/><circle r="3.4" fill="#DCE8DF"/><rect x="79" y="2" width="12" height="8" rx="2" fill="#E2AE2E" transform="rotate(23 82 6)"/></g></svg>'''

def ring():
    b = bands(36); out = []
    for i in range(72):
        a = i / 72 * math.tau - math.pi / 2; v = b[i if i < 36 else 71 - i] * 17 + 2
        out.append(f'M{math.cos(a) * 73:.1f} {math.sin(a) * 73:.1f}L{math.cos(a) * (73 + v):.1f} {math.sin(a) * (73 + v):.1f}')
    return f'<svg class="vz v-ring" viewBox="-100 -100 200 200" aria-hidden="true"><path d="{"".join(out)}" stroke="#E2AE2E" stroke-width="2" stroke-linecap="round"/></svg>'

def tide():
    def line(base, amp, ph): return "".join(f'{"L" if x else "M"}{x} {base - amp * (math.sin(x / 46 + ph) * .6 + math.sin(x / 21 + ph * 2) * .4) - 22 * math.exp(-((x - 150) / 110) ** 2):.1f}' for x in range(0, 681, 6))
    return f'<svg class="vz v-tide" viewBox="0 0 680 236" aria-hidden="true"><path d="{line(176, 12, 2)}L680 236L0 236Z" fill="#0E4A3B" opacity=".75"/><path d="{line(190, 13, 0)}L680 236L0 236Z" fill="#155B49"/><path d="{line(190, 13, 0)}" fill="none" stroke="#E2AE2E" stroke-width="2.5"/></svg>'

def kelp(w=680, h=236, n=40, clear=360, tall=104):
    b = bands(n, 9); out = []
    for i in range(n):
        x = (i + .5) / n * w; c = 1 if clear is None else min(1, max(0, (abs(x - clear) - 96) / 60)); H = 14 + b[i] * (16 + (tall - 16) * c); lean = math.sin(i * 1.7) * 9; col = "#E2AE2E" if i % 2 else "#155B49"
        out.append(f'<path d="M{x:.1f} {h}Q{x:.1f} {h - H * .5:.1f} {x + lean:.1f} {h - H:.1f}" fill="none" stroke="{col}" stroke-width="2" stroke-linecap="round"/>')
        for k in range(1, int(H / 11) + 1):
            f = k * 11 / H; px = x + lean * f * f; py = h - H * f; s = 1 if k % 2 else -1
            out.append(f'<ellipse cx="{px + s * 4.2:.1f}" cy="{py:.1f}" rx="4.8" ry="2" fill="{col}" transform="rotate({-32 * s} {px:.1f} {py:.1f})"/>')
    return f'<svg class="vz v-kelp" viewBox="0 0 {w} {h}" aria-hidden="true">{"".join(out)}</svg>'
