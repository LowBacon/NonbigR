"""List the mesh + pixel pairs a pipeline book recorded for chosen mesh programs.

python tools/book_pairs.py <census.log> <cache folder> [more cache folders ...]

Reads (never writes) the runtime's pipeline book in each cache folder
(`pipelines/known-pipelines.bin` and `pipelines/known-shaders.bin`, written during play with
VICTORY_PIPELINE_BOOK=1) and an offline census log. Takes the mesh programs the census says pass
D3D12's 32 KB mesh output limit, and prints every (mesh, pixel) pair the book holds for them, as
VICTORY_PAIRS wants it (`~mesh+~pixel,...`), so the offline batch can link and validate them
with VICTORY_MESH_LINK=1.

Programs are matched by the census's `~` tag: the first 8 hex digits of the BLAKE3 of the
container's code part (DXIL or ACCC), which does not depend on how the container is wrapped.
Needs the `blake3` package (pip install blake3). Nothing of the game leaves this PC.
"""
import os
import re
import struct
import sys

import blake3

STAGES = ["vertex", "pixel", "domain", "hull", "geometry", "compute", "amplification", "mesh"]


def oversize(census):
    out = set()
    for line in open(census, encoding='utf-8', errors='replace'):
        if 'output size is greater than 32768' in line and ' Ms ' in line:
            m = re.search(r'~([0-9a-f]{8}) Ms', line)
            if m:
                out.add(m.group(1))
    return out


def code8(container):
    """BLAKE3 (8 hex digits) of a DXBC-style container's DXIL or ACCC part."""
    if len(container) < 32 or container[:4] != b'DXBC':
        return None
    (count,) = struct.unpack_from('<I', container, 28)
    for i in range(count):
        (off,) = struct.unpack_from('<I', container, 32 + 4 * i)
        tag = container[off:off + 4]
        (size,) = struct.unpack_from('<I', container, off + 4)
        if tag in (b'DXIL', b'ACCC'):
            return blake3.blake3(container[off + 8:off + 8 + size]).hexdigest()[:8]
    return None


def shaders(path):
    """Full hash -> code tag, from known-shaders.bin (stage, hash, length, container)."""
    data = open(path, 'rb').read()
    out, at = {}, 0
    while at + 37 <= len(data):
        h = data[at + 1:at + 33]
        (n,) = struct.unpack_from('<I', data, at + 33)
        c = data[at + 37:at + 37 + n]
        if len(c) < n:
            break
        out[h] = code8(c)
        at += 37 + n
    return out


def pipelines(path):
    data = open(path, 'rb').read()
    at = 0
    while at + 4 <= len(data):
        (n,) = struct.unpack_from('<I', data, at)
        entry = data[at + 4:at + 4 + n]
        at += 4 + n
        if len(entry) < n or n < 17:
            break
        count = entry[16]
        rest = entry[17:]
        out = []
        for i in range(count):
            head = rest[i * 33:(i + 1) * 33]
            if len(head) < 33:
                break
            out.append((STAGES[head[0]] if head[0] < len(STAGES) else '?', head[1:33]))
        yield out


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    want = oversize(sys.argv[1])
    pairs, met = set(), set()
    for folder in sys.argv[2:]:
        p = os.path.join(folder, 'pipelines')
        if not os.path.isfile(os.path.join(p, 'known-pipelines.bin')):
            continue
        tags = shaders(os.path.join(p, 'known-shaders.bin'))
        for sh in pipelines(os.path.join(p, 'known-pipelines.bin')):
            ms = [tags.get(h) for s, h in sh if s == 'mesh']
            ps = [tags.get(h) for s, h in sh if s == 'pixel']
            for m in ms:
                if m in want:
                    met.add(m)
                    for q in ps:
                        if q:
                            pairs.add((m, q))
    sys.stderr.write(f'{len(want)} oversize mesh programs; {len(met)} met in the books; {len(pairs)} pairs\n')
    print(','.join(f'~{m}+~{p}' for m, p in sorted(pairs)))


if __name__ == '__main__':
    main()
