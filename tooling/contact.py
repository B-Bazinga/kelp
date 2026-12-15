"""Puts several pictures on one sheet, to look at them together."""
import sys
from PIL import Image
out, cols, crop, *files = sys.argv[1:]
box = [int(v) for v in crop.split(",")] if crop != "-" else None
ims = [Image.open(f).convert("RGB") for f in files]
ims = [i.crop(box) if box else i for i in ims]
w, h, c = max(i.width for i in ims), max(i.height for i in ims), int(cols)
sheet = Image.new("RGB", (w * c, h * -(-len(ims) // c)), "#888")
for n, i in enumerate(ims): sheet.paste(i, (n % c * w, n // c * h))
sheet.save(out)
