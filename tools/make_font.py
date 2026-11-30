"""Make NonbigR Display, the launcher's own heading face.

python -I tools/make_font.py

NonbigR Display is derived from Poppins (SIL Open Font License 1.1, which allows modified
versions under another name; Poppins declares no Reserved Font Name). The change gives it a
Miami speed look for headings, the wordmark and buttons:

- slanted 11 degrees, like signage seen at speed;
- set 4 % wider, so the slant does not crowd the letters;
- tracked out 24 units per 1000, for large sizes;
- named "NonbigR Display" in every name record (no Poppins name is kept as its name; the
  copyright line and the licence are kept, as the licence asks).

Writes crates/nonbigr-launcher/assets/fonts/NonbigRDisplay-Bold.ttf and -SemiBold.ttf.
Needs fontTools (pip install fonttools).
"""
import math
import os

from fontTools.ttLib import TTFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(HERE, '..', 'crates', 'nonbigr-launcher', 'assets', 'fonts')
SLANT = math.tan(math.radians(11))
WIDEN = 1.04
TRACK = 24  # per 1000 units of the em


def transform(font):
    upem = font['head'].unitsPerEm
    track = round(TRACK * upem / 1000)
    glyf = font['glyf']
    hmtx = font['hmtx']
    for name in font.getGlyphOrder():
        g = glyf[name]
        if g.isComposite():
            for c in g.components:
                c.x = round(c.x * WIDEN + c.y * SLANT)
        elif g.numberOfContours > 0:
            coords = g.coordinates
            for i, (x, y) in enumerate(coords):
                coords[i] = (round(x * WIDEN + y * SLANT), y)
        adv, lsb = hmtx[name]
        hmtx[name] = (round(adv * WIDEN) + (track if adv > 0 else 0), lsb)
    # Bounds and side bearings again.
    for name in font.getGlyphOrder():
        g = glyf[name]
        g.recalcBounds(glyf)
        adv, _ = hmtx[name]
        hmtx[name] = (adv, getattr(g, 'xMin', 0) if g.numberOfContours != 0 else 0)
    font['post'].italicAngle = -11.0
    font['hhea'].caretSlopeRise = 1000
    font['hhea'].caretSlopeRun = round(1000 * SLANT)
    # Kerning values were made for the upright, narrower letters: scaled with them.
    if 'GPOS' in font:
        for lookup in font['GPOS'].table.LookupList.Lookup:
            for sub in lookup.SubTable:
                scale_pairs(getattr(sub, 'ExtSubTable', sub))


def scale_pairs(sub):
    def fix(v):
        if v is not None and getattr(v, 'XAdvance', None):
            v.XAdvance = round(v.XAdvance * WIDEN)
    for ps in getattr(sub, 'PairSet', []) or []:
        for rec in ps.PairValueRecord:
            fix(rec.Value1)
    for c1 in getattr(sub, 'Class1Record', []) or []:
        for c2 in c1.Class2Record:
            fix(c2.Value1)


def rename(font, style):
    family, full = 'NonbigR Display', f'NonbigR Display {style}'
    ps = f'NonbigRDisplay-{style}'
    for rec in font['name'].names:
        if rec.nameID in (1, 16):
            rec.string = family
        elif rec.nameID in (2, 17):
            rec.string = style
        elif rec.nameID == 3:
            rec.string = f'NonbigR Display {style}; derived from Poppins'
        elif rec.nameID == 4:
            rec.string = full
        elif rec.nameID == 6:
            rec.string = ps
        elif rec.nameID == 5:
            rec.string = 'Version 1.000; derived from Poppins 4.003'
    # Italic, not regular, in both places a reader looks.
    font['OS/2'].fsSelection = (font['OS/2'].fsSelection | 1) & ~(1 << 6)
    font['head'].macStyle |= 2


def main():
    for style in ('Bold', 'SemiBold'):
        f = TTFont(os.path.join(FONTS, f'Poppins-{style}.ttf'))
        transform(f)
        rename(f, style)
        out = os.path.join(FONTS, f'NonbigRDisplay-{style}.ttf')
        f.save(out)
        print('wrote', os.path.normpath(out), os.path.getsize(out), 'bytes')


if __name__ == '__main__':
    main()
