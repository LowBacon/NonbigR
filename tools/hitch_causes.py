"""What the runtime was doing in the seconds that held a long frame (a stutter).

python tools/hitch_causes.py <runtime log> [ms, default 100]

For every per-second "frame times" line with a frame over `ms`, the log lines of that second
and the one before are tallied by kind (pipelines made, shaders translated, memory waited
for, textures, ...), then compared with the same tally over smooth seconds: kinds that are
much more common next to stutters are the likely causes.
"""
import collections
import re
import sys

ANSI = re.compile(r'\x1b\[[0-9;]*m')
TIMES = re.compile(r'frame times: (\d+) frames, median ([\d.]+) ms, p95 ([\d.]+), p99 ([\d.]+), longest ([\d.]+)')
KINDS = [
    ('pipeline made', re.compile(r'host (mesh )?pipeline ')),
    ('shader translated', re.compile(r'shader translated')),
    ('first bind of a pipeline', re.compile(r'first bind pipeline')),
    ('memory waited for', re.compile(r'waited for|MakeResident|resident')),
    ('texture work', re.compile(r'texture', re.I)),
    ('heap / descriptor', re.compile(r'descriptor|heap', re.I)),
    ('movie (Bink)', re.compile(r'bink|movie', re.I)),
    ('warning', re.compile(r' WARN ')),
]


def main():
    path = sys.argv[1]
    limit = float(sys.argv[2]) if len(sys.argv) > 2 else 100.0
    by_second = collections.defaultdict(collections.Counter)
    hitches, smooth = [], []
    for line in open(path, encoding='utf-8', errors='replace'):
        line = ANSI.sub('', line)
        second = line[:19]
        if len(second) < 19 or second[4] != '-':
            continue
        m = TIMES.search(line)
        if m:
            (hitches if float(m.group(5)) > limit else smooth).append((second, float(m.group(5))))
            continue
        for name, pattern in KINDS:
            if pattern.search(line):
                by_second[second][name] += 1
    def tally(seconds):
        total = collections.Counter()
        for s, _ in seconds:
            total.update(by_second.get(s, {}))
            # The second before: a frame is reported in the second it ends.
            prev = s[:-2] + f'{(int(s[-2:]) - 1) % 60:02d}'
            total.update(by_second.get(prev, {}))
        return total
    h, s = tally(hitches), tally(smooth)
    print(f'{len(hitches)} seconds with a frame over {limit:.0f} ms, {len(smooth)} without')
    print(f'{"kind":28s} {"per hitch second":>18s} {"per smooth second":>18s} {"ratio":>7s}')
    for name, _ in KINDS:
        a = h[name] / max(1, len(hitches))
        b = s[name] / max(1, len(smooth))
        ratio = a / b if b else float('inf') if a else 1.0
        print(f'{name:28s} {a:18.2f} {b:18.2f} {ratio:7.1f}')
    worst = sorted(hitches, key=lambda x: -x[1])[:8]
    print('\nlongest frames:')
    for sec, ms in worst:
        kinds = by_second.get(sec, collections.Counter())
        print(f'  {sec}  {ms:7.1f} ms  ' + ', '.join(f'{k} {v}' for k, v in kinds.most_common(4)))


if __name__ == '__main__':
    main()
