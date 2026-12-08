"""Draw the README's status badges and progress chart (docs/img/*.svg) and write the README's
progress board (between <!-- board:start --> and <!-- board:end -->), all from docs/progress.json.

python -I tools/make_status_images.py

Edit docs/progress.json (and BADGES below) with measured numbers only, then run it and commit.
"""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'docs', 'img')

# (file, label, value, colour)
BADGES = [
    ('badge-shaders.svg', 'DXIL validator', '25,694 / 25,694 (100 %)', '#2e9e4f'),
    ('badge-fps.svg', 'world fps', '13.7-20.5 median, goal 30', '#d9822b'),
    ('badge-fsr.svg', 'AMD FSR', '3.1.6 (earlier runtime)', '#7cb342'),
    ('badge-raytracing.svg', 'ray tracing', 'experimental', '#d9822b'),
    ('badge-tested.svg', 'tested on', 'RTX 4070 Ti · 32 GB', '#555'),
]

# The road to a playable build: docs/progress.json (the launcher shows the same file).
import json

PROGRESS = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'docs', 'progress.json'), encoding='utf-8'))


def percent(area):
    if area['kind'] == 'measured':
        return min(100.0, 100.0 * area['done'] / area['total'])
    return 20.0 * area['step']


def overall(progress):
    total = sum(a['weight'] for a in progress['areas'])
    return sum(a['weight'] * percent(a) for a in progress['areas']) / total


def note(area):
    if area['kind'] == 'measured':
        d, t = area['done'], area['total']
        fmt = (lambda v: f'{v:,}') if float(d).is_integer() and float(t).is_integer() else (lambda v: f'{v}')
        return f'{fmt(d)} of {fmt(t)}'
    return ['', 'found', 'cause known', 'fixed and waiting for a game test', 'seen in game', 'done'][area['step']]


def bar(p, width):
    full = int(p / 100 * width + 1e-9)
    return '█' * full + '░' * (width - full)


def mark(p):
    return '✅' if p >= 100 else '🟢' if p >= 80 else '🟡' if p >= 40 else '🔴'


def board(progress):
    """The README's board: the overall figure and one row per area, as the launcher shows them."""
    whole = overall(progress)
    rows = [f'### Overall: **{whole:.0f} %** of the way to a playable build', '',
            f'`{bar(whole, 40)}` **{whole:.1f} %** (updated {progress["updated"]})', '',
            '| | Area | Progress | Weight |', '|:-:|---|---|--:|']
    evidence = []
    for a in progress['areas']:
        p = percent(a)
        shown = f'{p:.1f}'.rstrip('0').rstrip('.') if p < 99 else '100'
        if 99 <= p < 100:
            shown = f'{int(p * 1000) / 1000:.3f}'  # cut, never rounded up to 100
        rows.append(f"| {mark(p)} | {a['name']} | `{bar(p, 20)}` **{shown} %** ({note(a)}) | {a['weight']} |")
        evidence.append(f"- **{a['name']}**: {a['evidence']}")
    # The evidence is long: folded under the table, so the board reads at a glance.
    rows += ['', '<details>', '<summary><b>Evidence for each area</b> (what was measured or seen, and when)</summary>', '']
    rows += evidence + ['', '</details>']
    return '\n'.join(rows)


def write_board(progress):
    readme = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'README.md')
    text = open(readme, encoding='utf-8').read()
    start, end = '<!-- board:start -->', '<!-- board:end -->'
    if start not in text or end not in text:
        print('README has no board markers: board not written')
        return
    head, rest = text.split(start, 1)
    _, tail = rest.split(end, 1)
    with open(readme, 'w', encoding='utf-8', newline='\n') as f:
        f.write(head + start + '\n' + board(progress) + '\n' + end + tail)
    print('wrote the README board')


def text_width(s, size=11):
    # Verdana-ish average advance; good enough for badge boxes.
    return int(sum(0.68 if c not in 'il.,:;|1 ' else 0.36 for c in s) * size) + 14


def badge(label, value, colour):
    lw, vw = text_width(label), text_width(value)
    w = lw + vw
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="20" role="img" aria-label="{label}: {value}">
<title>{label}: {value}</title>
<linearGradient id="s" x2="0" y2="100%"><stop offset="0" stop-color="#bbb" stop-opacity=".1"/><stop offset="1" stop-opacity=".1"/></linearGradient>
<clipPath id="r"><rect width="{w}" height="20" rx="3" fill="#fff"/></clipPath>
<g clip-path="url(#r)"><rect width="{lw}" height="20" fill="#555"/><rect x="{lw}" width="{vw}" height="20" fill="{colour}"/><rect width="{w}" height="20" fill="url(#s)"/></g>
<g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" font-size="11">
<text x="{lw / 2}" y="15" fill="#010101" fill-opacity=".3">{label}</text><text x="{lw / 2}" y="14">{label}</text>
<text x="{lw + vw / 2}" y="15" fill="#010101" fill-opacity=".3">{value}</text><text x="{lw + vw / 2}" y="14">{value}</text>
</g></svg>
'''


def colour_for(p):
    if p >= 99.5:
        return '#2e9e4f'
    if p >= 60:
        return '#7cb342'
    if p >= 40:
        return '#d9822b'
    return '#c0392b'


def chart(progress):
    areas = sorted(progress['areas'], key=lambda a: -a['weight'])
    row, left, bar = 30, 300, 330
    head = 118
    h = head + row * len(areas) + 40
    w = left + bar + 260
    whole = overall(progress)
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="NonbigR: {whole:.0f} % of the way to a playable build">',
           '<defs><linearGradient id="g" x1="0" x2="1"><stop offset="0" stop-color="#ff3ea5"/><stop offset="1" stop-color="#8b5cf6"/></linearGradient></defs>',
           '<style>text{font-family:Segoe UI,Helvetica,Arial,sans-serif;font-size:13px;fill:#24292f}'
           '.t{font-size:17px;font-weight:700}.big{font-size:30px;font-weight:800}.n{fill:#57606a;font-size:11.5px}.p{font-weight:600}.w{fill:#57606a;font-size:11px}'
           '@media (prefers-color-scheme:dark){text{fill:#e6edf3}.n,.w{fill:#9198a1}.bg{fill:#30363d}}</style>',
           f'<rect width="{w}" height="{h}" rx="10" fill="none" stroke="#d0d7de"/>',
           f'<text x="18" y="32" class="t">{progress["title"]}</text>',
           f'<text x="{w - 18}" y="32" class="n" text-anchor="end">updated {progress["updated"]}</text>',
           f'<rect class="bg" x="18" y="48" width="{w - 150}" height="26" rx="13" fill="#eaeef2"/>',
           f'<rect x="18" y="48" width="{(w - 150) * whole / 100:.1f}" height="26" rx="13" fill="url(#g)"/>',
           f'<text x="{w - 18}" y="72" class="big" text-anchor="end">{whole:.0f} %</text>',
           '<text x="18" y="96" class="n">Weighted average of the areas below. Measured ratios where one exists; otherwise the step on docs/STATUS.md (20 % a step).</text>',
           f'<text x="{left - 10}" y="{head - 6}" class="w" text-anchor="end">weight</text>']
    for i, a in enumerate(areas):
        y = head + i * row
        p = percent(a)
        filled = bar * p / 100
        out.append(f'<text x="18" y="{y + 14}">{a["name"]}</text>')
        out.append(f'<text x="{left - 10}" y="{y + 14}" class="w" text-anchor="end">{a["weight"]}</text>')
        out.append(f'<rect class="bg" x="{left}" y="{y + 2}" width="{bar}" height="16" rx="5" fill="#eaeef2"/>')
        if filled > 0:
            out.append(f'<rect x="{left}" y="{y + 2}" width="{filled:.1f}" height="16" rx="5" fill="{colour_for(p)}"/>')
        # Never rounded up to 100: 99.996 shows as 99.99.
        shown = f'{int(p * 100) / 100:.2f}' if 99 <= p < 100 else f'{p:.0f}'
        out.append(f'<text x="{left + bar + 10}" y="{y + 15}" class="p">{shown} %</text>')
        out.append(f'<text x="{left + bar + 60}" y="{y + 15}" class="n">{note(a)}</text>')
    out.append('</svg>\n')
    return '\n'.join(out)


# World frame rate, median of a run's world frames (3,000+ draws), RTX 4070 Ti, in the order measured.
# (label under the point, fps). Measured runs only: see docs/PERFORMANCE_OPTIMIZATION.md.
FPS_HISTORY = [
    ('start', 3.0),
    ('GPU copies', 3.7),
    ('remap locks', 4.8),
    ('lock-free', 5.8),
    ('fxceless', 6.7),
    ('0x1c8 off', 7.7),
    ('wave-wide', 6.8),
    ('asset room', 6.7),
    ('CPU switches', 6.9),
    ('fxceless 11-27', 6.3),
    ('new base', 14.2),
]


def fps_chart(points, goals=(10, 30)):
    w, h, left, bottom, top = 860, 300, 56, 40, 30
    plot_w, plot_h = w - left - 30, h - top - bottom
    most = max(goals[-1], max(p[1] for p in points))
    x = lambda i: left + plot_w * i / max(1, len(points) - 1)
    y = lambda v: top + plot_h * (1 - v / most)
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="World frame rate over time">',
           '<style>text{font-family:Segoe UI,Helvetica,Arial,sans-serif;font-size:12px;fill:#24292f}.t{font-size:16px;font-weight:600}'
           '.n{fill:#57606a;font-size:11px}@media (prefers-color-scheme:dark){text{fill:#e6edf3}.n{fill:#9198a1}}</style>',
           f'<rect width="{w}" height="{h}" rx="8" fill="none" stroke="#d0d7de"/>',
           '<text x="16" y="22" class="t">World frame rate (median fps, RTX 4070 Ti)</text>']
    for g in goals:
        out.append(f'<line x1="{left}" x2="{left + plot_w}" y1="{y(g):.1f}" y2="{y(g):.1f}" stroke="#d9822b" stroke-dasharray="6 4"/>')
        out.append(f'<text x="{left + plot_w - 70}" y="{y(g) - 5:.1f}" class="n">goal {g} fps</text>')
    for v in range(0, int(most) + 1, 5):
        out.append(f'<text x="{left - 28}" y="{y(v) + 4:.1f}" class="n">{v}</text>')
        out.append(f'<line x1="{left}" x2="{left + plot_w}" y1="{y(v):.1f}" y2="{y(v):.1f}" stroke="#d0d7de" stroke-opacity=".5"/>')
    path = ' '.join(f'{"M" if i == 0 else "L"}{x(i):.1f},{y(v):.1f}' for i, (_, v) in enumerate(points))
    out.append(f'<path d="{path}" fill="none" stroke="#2e9e4f" stroke-width="2.5"/>')
    for i, (label, v) in enumerate(points):
        out.append(f'<circle cx="{x(i):.1f}" cy="{y(v):.1f}" r="4" fill="#2e9e4f"/>')
        out.append(f'<text x="{x(i) - 10:.1f}" y="{y(v) - 9:.1f}">{v}</text>')
        out.append(f'<text x="{x(i) - 22:.1f}" y="{h - 14}" class="n">{label}</text>')
    out.append('</svg>\n')
    return '\n'.join(out)


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, label, value, colour in BADGES:
        with open(os.path.join(OUT, name), 'w', encoding='utf8') as f:
            f.write(badge(label, value, colour))
    with open(os.path.join(OUT, 'progress.svg'), 'w', encoding='utf8') as f:
        f.write(chart(PROGRESS))
    whole = overall(PROGRESS)
    with open(os.path.join(OUT, 'badge-playable.svg'), 'w', encoding='utf8') as f:
        f.write(badge('playable build', f'{whole:.0f} %', colour_for(whole)))
    print(f'playable: {whole:.1f} %')
    with open(os.path.join(OUT, 'fps-history.svg'), 'w', encoding='utf8') as f:
        f.write(fps_chart(FPS_HISTORY))
    print('wrote', len(BADGES), 'badges, progress.svg and fps-history.svg to', os.path.normpath(OUT))
    write_board(PROGRESS)


main()
