"""Summarize a runtime profile (VICTORY_PROFILE output) for one thread, with function names.

python tools/profile_report.py <profile.txt> <thread name> <runtime exe> [top N]

Reads the sampled stacks of the named thread, resolves `<runtime exe>+rva` frames with
llvm-symbolizer (the build's PDB beside or named in the exe), and prints where the samples are:
the innermost function (self) and every function on the stack (inclusive), as shares of the
thread's samples. Frames in Windows' or the driver's DLLs are named by their module.
"""
import collections
import os
import re
import subprocess
import sys


def main():
    path, name, exe = sys.argv[1], sys.argv[2], sys.argv[3]
    module = os.path.basename(exe) + '+'
    top = int(sys.argv[4]) if len(sys.argv) > 4 else 30
    ids = set()
    stacks = []
    for line in open(path, encoding='utf-8', errors='replace'):
        if line.startswith('thread '):
            parts = line.split()
            if len(parts) >= 6 and parts[5] == name:
                ids.add(parts[1])
        elif line.startswith('stack '):
            parts = line.split(' ', 4)
            if len(parts) == 5 and parts[1] in ids:
                stacks.append((int(parts[3]), parts[4].strip().split(';')))
    total = sum(c for c, _ in stacks)
    rvas = sorted({f.split('+')[1] for _, fr in stacks for f in fr if f.startswith(module)})
    names = {}
    if rvas:
        out = subprocess.run(['llvm-symbolizer', f'--obj={exe}', '--relative-address', '--functions=linkage', '--demangle', '--no-inlines'],
                             input='\n'.join(rvas) + '\n', capture_output=True, text=True).stdout
        blocks = [b for b in out.split('\n\n') if b.strip()]
        for rva, b in zip(rvas, blocks):
            fn = b.strip().split('\n')[0]
            fn = re.sub(r'::h[0-9a-f]{16}$', '', fn)
            names[rva] = fn
    def label(f):
        if f.startswith(module):
            return names.get(f.split('+')[1], f)
        return f.split('+')[0]
    self_c = collections.Counter()
    incl = collections.Counter()
    for c, fr in stacks:
        labels = [label(f) for f in fr if f]
        if not labels:
            continue
        self_c[labels[0]] += c
        for l in set(labels):
            incl[l] += c
    print(f'{name}: {total} samples')
    print('\n-- self (innermost) --')
    for l, c in self_c.most_common(top):
        print(f'{100 * c / total:5.1f}%  {l[:150]}')
    print('\n-- inclusive --')
    for l, c in incl.most_common(top):
        print(f'{100 * c / total:5.1f}%  {l[:150]}')


if __name__ == '__main__':
    main()
