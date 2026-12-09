"""Import audit of the title executable against NonbigR's current runtime.

python -I audit_imports.py <exe> <registry.tsv> <runtime checkout> <out.tsv>

Reads the PE import table (read-only), resolves each import the way the runtime's chain does
(HLE registry, then the host allow-list through System32, then the DLLs the title ships), and,
for HLE functions, finds the implementation and flags bodies that refuse or simplify inputs
(`shortcut`, `E_NOTIMPL`, `unimplemented!`, `todo!`). Prints totals to compare with the
runtime's own `bound` line.
"""
import ctypes
import os
import re
import struct
import sys
from ctypes import wintypes
from pathlib import Path

exe, reg_path, tree, out_path = sys.argv[1:5]


def rva_to_off(sections, rva):
    for va, vsize, raw, rsize in sections:
        if va <= rva < va + max(vsize, rsize):
            return rva - va + raw
    raise ValueError(hex(rva))


def imports(path):
    d = Path(path).read_bytes()
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    assert d[pe:pe + 4] == b"PE\0\0"
    nsec = struct.unpack_from("<H", d, pe + 6)[0]
    opt_size = struct.unpack_from("<H", d, pe + 20)[0]
    opt = pe + 24
    assert struct.unpack_from("<H", d, opt)[0] == 0x20B
    imp_rva = struct.unpack_from("<I", d, opt + 112 + 8)[0]
    sec = opt + opt_size
    sections = [struct.unpack_from("<IIII", d, sec + i * 40 + 8) for i in range(nsec)]
    sections = [(va, vs, raw, rs) for (vs, va, rs, raw) in sections]
    off = rva_to_off(sections, imp_rva)
    out = []
    while True:
        oft, _, _, name_rva, ft = struct.unpack_from("<IIIII", d, off)
        if name_rva == 0:
            break
        no = rva_to_off(sections, name_rva)
        dll = d[no:d.index(b"\0", no)].decode()
        t = rva_to_off(sections, oft or ft)
        while True:
            v = struct.unpack_from("<Q", d, t)[0]
            if v == 0:
                break
            if v >> 63:
                out.append((dll, f"#{v & 0xFFFF}"))
            else:
                h = rva_to_off(sections, v & 0x7FFFFFFF) + 2
                out.append((dll, d[h:d.index(b"\0", h)].decode()))
            t += 8
        off += 20
    return out


reg = []
host = []
for line in Path(reg_path).read_text(encoding="utf-8").splitlines():
    f = line.split("\t")
    if f[0] == "export":
        reg.append((f[1], f[2].split(","), f[3]))
    elif f[0] == "host":
        host.append(f[1])


def match(pats, dll):
    dll = dll.lower()
    return any(dll.startswith(p[:-1]) if p.endswith("*") else dll == p for p in pats)


k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.LoadLibraryExW.restype = wintypes.HMODULE
k32.LoadLibraryExW.argtypes = [wintypes.LPCWSTR, wintypes.HANDLE, wintypes.DWORD]
k32.GetProcAddress.restype = ctypes.c_void_p
k32.GetProcAddress.argtypes = [wintypes.HMODULE, ctypes.c_void_p]
LOAD_LIBRARY_SEARCH_SYSTEM32 = 0x800
_mods = {}


def host_has(dll, name):
    if dll not in _mods:
        _mods[dll] = k32.LoadLibraryExW(dll, None, LOAD_LIBRARY_SEARCH_SYSTEM32)
    h = _mods[dll]
    if not h:
        return False
    if name.startswith("#"):
        return bool(k32.GetProcAddress(h, ctypes.c_void_p(int(name[1:]))))
    return bool(k32.GetProcAddress(h, ctypes.c_char_p(name.encode())))


title_dir = Path(exe).parent
srcs = [p for p in Path(tree, "crates").rglob("*.rs")] + [p for p in Path(tree, "apps").rglob("*.rs")]
texts = {p: p.read_text(encoding="utf-8", errors="replace") for p in srcs}
MARK = re.compile(r"shortcut|E_NOTIMPL|unimplemented!|todo!")


def locate(name):
    if name.startswith("#"):
        return None, []
    pat = re.compile(r"(pub(\([a-z]+\))? )?(unsafe )?extern \"(system|C)\" fn " + re.escape(name) + r"\b")
    for p, t in texts.items():
        m = pat.search(t)
        if not m:
            continue
        line = t.count("\n", 0, m.start()) + 1
        # The doc comment above and the body below, to the next top-level item.
        start = t.rfind("\n\n", 0, m.start())
        nxt = re.search(r"\n(pub |fn |#\[|static |const |struct |impl |mod |//! )", t[m.end():])
        body = t[start: m.end() + (nxt.start() if nxt else 4000)]
        marks = sorted({x.group(0) for x in MARK.finditer(body)})
        rel = p.relative_to(tree).as_posix()
        return f"{rel}:{line}", marks
    return None, []


rows = []
tot = {"hle": 0, "host": 0, "title": 0, "missing": 0}
for dll, name in imports(exe):
    served = [m for m, pats, n in reg if n == name and match(pats, dll)]
    if served:
        where, marks = locate(name)
        status = "hle"
    elif match(host, dll) and host_has(dll, name):
        status, where, marks = "host", "System32", []
    elif (title_dir / dll).exists():
        status, where, marks = "title", dll, []
    else:
        status, where, marks = "missing", "", []
    tot[status] += 1
    rows.append((dll, name, status, served[0] if served else "", where or "", ",".join(marks)))

with open(out_path, "w", encoding="utf-8", newline="\n") as f:
    for r in rows:
        f.write("\t".join(r) + "\n")
print("imports", len(rows), tot)
print("hle with marks:", sum(1 for r in rows if r[2] == "hle" and r[5]))
print("hle not located:", [r[1] for r in rows if r[2] == "hle" and not r[4]])
