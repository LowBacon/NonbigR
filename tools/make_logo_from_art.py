"""NonbigR's logo: the project owner's artwork (Logo.png: the sunset gradient and the palms),
with NonbigR's own mark on it: a slanted, glowing N and a small five-pointed star sparkling at
its top right.

python tools/make_logo_from_art.py <path to Logo.png>

The letter mark of the owner's picture is taken out first: its glowing pixels (the parts
clearly brighter than the picture's own gradient) are painted over with that gradient, fitted
to the rest of the picture; the palms and colours stay as the owner made them. Then the N of
tools/make_logo.py and the star are drawn.

Writes, at full quality:
  crates/nonbigr-launcher/assets/  logo.png (1024), logo-256.png, nonbigr.ico (the app's)
  branding/                        NonbigR-logo-1024/512/256/128/64.png, NonbigR-logo.webp,
                                   NonbigR.ico (16-256 px): for anything else
"""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import make_logo  # noqa: E402

N = make_logo.N
OUT = make_logo.OUT
BRANDING = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'branding')


def background(src):
    img = np.asarray(Image.open(src).convert('RGB').resize((N, N), Image.LANCZOS)).astype(np.float32)
    h, w, _ = img.shape
    y, x = np.mgrid[0:h, 0:w].astype(np.float32) / (N - 1)
    lum = img.mean(axis=2)
    sat = img.max(axis=2) - img.min(axis=2)
    keep = (lum > 70) & (sat > 90)
    basis = np.stack([np.ones_like(x), x, y, x * x, y * y, x * y], axis=-1)
    grad = np.zeros_like(img)
    for c in range(3):
        coef, *_ = np.linalg.lstsq(basis[keep], img[..., c][keep], rcond=None)
        grad[..., c] = basis @ coef
    grad = np.clip(grad, 0, 255)
    excess = lum - grad.mean(axis=2)
    mask = Image.fromarray(((excess > 7) * 255).astype(np.uint8), "L")
    mask = mask.filter(ImageFilter.MaxFilter(61)).filter(ImageFilter.GaussianBlur(30))
    m = np.asarray(mask).astype(np.float32)[..., None] / 255.0
    # Not over the palms (much darker than the gradient).
    palm = np.clip((-excess - 12) / 14, 0, 1)[..., None]
    m = m * (1 - palm)
    out = img * (1 - m) + grad * m
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), 'RGB').convert('RGBA')


def star_layer(cx, cy, r):
    """A five-pointed star, white with a pink glow, slanted like the N."""
    shape = Image.new('L', (N, N), 0)
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        rr = r if i % 2 == 0 else r * 0.42
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    ImageDraw.Draw(shape).polygon(pts, fill=255)
    shear = 0.18
    shape = shape.transform((N, N), Image.AFFINE, (1, shear, -shear * cy, 0, 1, 0), resample=Image.BICUBIC)
    out = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    for blur, colour, gain in [(30, (255, 80, 220), 1.8), (10, (255, 160, 245), 1.5)]:
        m = shape.filter(ImageFilter.GaussianBlur(blur)).point(lambda v, g=gain: min(255, int(v * g)))
        out = Image.alpha_composite(out, Image.merge('RGBA', (*[Image.new('L', (N, N), c) for c in colour], m)))
    white = Image.merge('RGBA', (Image.new('L', (N, N), 255), Image.new('L', (N, N), 250), Image.new('L', (N, N), 255), shape))
    return Image.alpha_composite(out, white)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    img = background(sys.argv[1])
    img = Image.alpha_composite(img, make_logo.monogram())
    # The star sparkles above the N's right bar.
    img = Image.alpha_composite(img, star_layer(cx=742, cy=214, r=70))
    img.putalpha(ImageChops.multiply(img.getchannel('A'), make_logo.rounded_mask(N, 200)))
    os.makedirs(OUT, exist_ok=True)
    img.save(os.path.join(OUT, 'logo.png'), optimize=True)
    img.resize((256, 256), Image.LANCZOS).save(os.path.join(OUT, 'logo-256.png'), optimize=True)
    sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    img.save(os.path.join(OUT, 'nonbigr.ico'), sizes=sizes)
    os.makedirs(BRANDING, exist_ok=True)
    for side in (1024, 512, 256, 128, 64):
        img.resize((side, side), Image.LANCZOS).save(os.path.join(BRANDING, f'NonbigR-logo-{side}.png'), optimize=True)
    img.save(os.path.join(BRANDING, 'NonbigR-logo.webp'), quality=92)
    img.save(os.path.join(BRANDING, 'NonbigR.ico'), sizes=sizes)
    print('wrote the app icons to', os.path.normpath(OUT), 'and the logo set to', os.path.normpath(BRANDING))


if __name__ == '__main__':
    main()
