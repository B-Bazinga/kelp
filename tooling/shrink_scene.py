"""Reduce a generated 16:9 scene to its real 480x270 pixel grid with a small palette.
Usage: python shrink_scene.py SOURCE.png OUT.png"""
import sys
from PIL import Image
src, out = sys.argv[1:3]
im = Image.open(src).convert("RGB"); W, H = 480, 270
small = im.transform((W, H), Image.Transform.AFFINE, (im.width / W, 0, 0, 0, im.height / H, 0), Image.Resampling.NEAREST)
small.quantize(255, method=Image.Quantize.MAXCOVERAGE, kmeans=3, dither=Image.Dither.NONE).save(out, optimize=True)
