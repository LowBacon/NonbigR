"""Frame times per switch combination from an in-run A/B log (VICTORY_AB, `--features ab`).

python tools/ab_report.py <runtime log>

The runtime logs one line per phase: "A/B phase N bits B on [names]: F frames, mean M ms,
median D, p90 P, ...". Phases are grouped by their bits; for each combination the median of
the phases' medians and means is printed, and for each switch alone the frames-weighted mean
frame time with it on against off (every other switch mixed alike, since all combinations
come in turn).
"""
import collections
import re
import statistics
import sys

ANSI = re.compile(r'\x1b\[[0-9;]*m')
PHASE = re.compile(r'A/B phase (\d+) bits (\d+) on \[([^\]]*)\]: (\d+) frames, mean ([\d.]+) ms, median ([\d.]+), p90 ([\d.]+), (\d+) draws a frame')
MIN_DRAWS = 2000
ASKED = re.compile(r'VICTORY_AB=([^\s"]+)')


def main():
    path = sys.argv[1]
    phases, names, seen = [], None, {}
    for line in open(path, encoding='utf-8', errors='replace'):
        line = ANSI.sub('', line)
        if names is None:
            m = ASKED.search(line)
            if m:
                names = m.group(1).split(',')[1:]
        m = PHASE.search(line)
        if m:
            # A phase with one switch on names that switch's bit.
            bits, on = int(m.group(2)), m.group(3).replace(',', ' ').split()
            if len(on) == 1 and bits and bits & (bits - 1) == 0:
                seen[bits.bit_length() - 1] = on[0]
            phases.append({
                'bits': int(m.group(2)), 'frames': int(m.group(4)),
                'mean': float(m.group(5)), 'median': float(m.group(6)), 'p90': float(m.group(7)),
                'draws': int(m.group(8)),
            })
    if not phases:
        print('no A/B phases in the log')
        return
    # Menus and the load into the world draw a few hundred a frame: only the world's phases,
    # and the first of those (it may hold the end of the load) left out.
    world = [p for p in phases if p['draws'] >= MIN_DRAWS]
    phases = world[1:]
    if not names:
        count = max(seen, default=-1) + 1
        names = [seen.get(i, f'switch{i}') for i in range(max(count, 1))]
    by = collections.defaultdict(list)
    for p in phases:
        by[p['bits']].append(p)
    print(f'{len(phases)} phases')
    print(f'{"on":40s} {"phases":>6s} {"median ms":>10s} {"mean ms":>8s} {"p90 ms":>7s} {"fps":>6s}')
    for bits in sorted(by):
        ps = by[bits]
        on = [n for i, n in enumerate(names) if bits >> i & 1] or ['(none)']
        med = statistics.median(p['median'] for p in ps)
        mean = statistics.median(p['mean'] for p in ps)
        p90 = statistics.median(p['p90'] for p in ps)
        print(f'{",".join(on)[:40]:40s} {len(ps):6d} {med:10.1f} {mean:8.1f} {p90:7.1f} {1000 / mean:6.1f}')
    print('\neach switch on vs off (frames-weighted mean frame time):')
    for i, n in enumerate(names):
        def avg(sel):
            ps = [p for p in phases if bool(p['bits'] >> i & 1) == sel]
            f = sum(p['frames'] for p in ps)
            return sum(p['mean'] * p['frames'] for p in ps) / f if f else float('nan'), len(ps)
        (on, a), (off, b) = avg(True), avg(False)
        print(f'  {n:32s} on {on:6.1f} ms ({a} phases)  off {off:6.1f} ms ({b} phases)  change {on - off:+.1f} ms')


if __name__ == '__main__':
    main()
