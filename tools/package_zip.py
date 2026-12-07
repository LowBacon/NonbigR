#!/usr/bin/env python3
"""NonbigR V1's ZIP: build it from a built runtime, and check a ZIP the way a player gets it.

    python tools/package_zip.py build  --runtime <nonbigr-runtime.exe> --runtime-src <Darner+patch tree>
                                       --version 1.0.0 [--out dist]
    python tools/package_zip.py verify dist/NonbigR-1.0.0-win64.zip

`build` lays out one folder (README.txt, Start.bat, Diagnose.bat, NonbigR-Runtime.exe, config/,
licenses/, logs/, CHANGELOG.md, SHA256SUMS.txt), zips it and writes the ZIP's own SHA-256 beside
it. It refuses a runtime that is not NonbigR's, or one whose build paths name a user folder
(build it with --remap-path-prefix, see docs/engineering/V1_ZIP_PLAN.md).

`verify` extracts the ZIP into a fresh folder whose path has spaces and non-ASCII letters,
checks every entry's name, every file against SHA256SUMS.txt (nothing missing, nothing extra),
the required files and licenses, and runs Start.bat and Diagnose.bat in copies of the folder
where NonbigR-Runtime.exe is missing or is a text file. It never starts the runtime or a game.

Nothing here downloads anything. `build` runs `cargo metadata` in the runtime's tree (offline,
from its Cargo.lock) to list the crates built into the program and copy their license files.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TEMPLATE = REPO / "packaging" / "zip"
RUNTIME_NAME = "NonbigR-Runtime.exe"
TARGET = "x86_64-pc-windows-msvc"

# What only NonbigR's runtime carries (the F1 menu's credit line and its own switch).
MARKERS = (b"GITHUB.COM/LOWBACON/NONBIGR", b"NONBIGR_AUDIO_DELAY_MS")

# Every file a ZIP holds, besides licenses/LICENSES/** (one folder per library).
REQUIRED = (
    "Start.bat",
    "Diagnose.bat",
    RUNTIME_NAME,
    "README.txt",
    "CHANGELOG.md",
    "SHA256SUMS.txt",
    "config/nonbigr.toml",
    "config/nonbigr.example.toml",
    "logs/README.txt",
    "licenses/LICENSE-GPL-3.0.txt",
    "licenses/THIRD_PARTY.md",
    "licenses/RUST_CRATES.md",
)
# Batch files must have CRLF line ends: cmd misreads labels in LF-only files.
CRLF = (".bat",)
TEXT = (".bat", ".txt", ".md", ".toml")

# A user folder in a path (C:\Users\<name>\ or /Users/<name>/); the name itself is not kept.
USER_PATH = re.compile(rb"[A-Za-z]:[\\/]+Users[\\/]+([^\\/\x00\r\n\"']{1,64})[\\/]", re.IGNORECASE)
# Windows' own profiles, which name no person.
NOT_A_PERSON = {b"public", b"default", b"all users", b"default user"}

LICENSE_FILE = re.compile(r"^(licen[cs]e|copying|notice|unlicense|copyright)", re.IGNORECASE)


class PackageError(Exception):
    pass


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def user_paths(data: bytes) -> int:
    """How many places in `data` name a person's user folder."""
    return sum(1 for m in USER_PATH.finditer(data) if m.group(1).strip().lower() not in NOT_A_PERSON)


def check_runtime(exe: Path) -> None:
    if not exe.is_file():
        raise PackageError(f"no runtime at {exe}")
    data = exe.read_bytes()
    missing = [m.decode() for m in MARKERS if m not in data]
    if missing:
        raise PackageError(f"{exe} is not NonbigR's runtime (it lacks {', '.join(missing)})")
    found = user_paths(data)
    if found:
        raise PackageError(
            f"{exe} names a user folder in {found} place(s) (build paths of its source and of "
            "cargo's registry): build it again with --remap-path-prefix as "
            "docs/engineering/V1_ZIP_PLAN.md shows, so no one's user name ships in the program"
        )


def crates_in(runtime_src: Path) -> list[dict]:
    """The crates.io packages built into nonbigr-runtime.exe for 64-bit Windows: normal
    dependencies only (build scripts and tests do not ship), the workspace's own left out."""
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--offline", "--filter-platform", TARGET],
        cwd=runtime_src, capture_output=True, text=True, encoding="utf-8",
    )
    if out.returncode != 0:
        raise PackageError(f"cargo metadata failed in {runtime_src}:\n{out.stderr.strip()}")
    meta = json.loads(out.stdout)
    packages = {p["id"]: p for p in meta["packages"]}
    members = set(meta["workspace_members"])
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    root = next((i for i in members if packages[i]["name"] == "nonbigr-runtime"), None)
    if root is None:
        raise PackageError(f"{runtime_src} has no nonbigr-runtime package")
    seen, todo = set(), [root]
    while todo:
        node = nodes[todo.pop()]
        for dep in node["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]) and dep["pkg"] not in seen:
                seen.add(dep["pkg"])
                todo.append(dep["pkg"])
    found = []
    for pid in seen - members:
        p = packages[pid]
        folder = Path(p["manifest_path"]).parent
        files = sorted(f for f in folder.iterdir() if f.is_file() and LICENSE_FILE.match(f.name))
        found.append({
            "name": p["name"], "version": p["version"], "license": p.get("license") or "",
            "repository": p.get("repository") or "", "files": files,
        })
    return sorted(found, key=lambda c: (c["name"], c["version"]))


def write_licenses(stage: Path, runtime_src: Path, crates: list[dict]) -> None:
    lic = stage / "licenses"
    (lic / "LICENSES").mkdir(parents=True)
    shutil.copyfile(runtime_src / "LICENSE", lic / "LICENSE-GPL-3.0.txt")
    shutil.copyfile(REPO / "THIRD_PARTY.md", lic / "THIRD_PARTY.md")
    # C++ and shader code built into the runtime from its own tree, with their notices.
    vendored = [
        ("D3D12MemoryAllocator", runtime_src / "crates" / "nonbigr-gpu" / "d3d12ma", ("LICENSE.txt", "NOTICES.txt")),
        ("sharpen", runtime_src / "crates" / "nonbigr-gpu" / "src" / "sharpen", ("LICENSE",)),
    ]
    for name, folder, files in vendored:
        for f in files:
            if not (folder / f).is_file():
                raise PackageError(f"{folder / f} is missing: the runtime tree is not the one this script knows")
            (lic / "LICENSES" / name).mkdir(exist_ok=True)
            shutil.copyfile(folder / f, lic / "LICENSES" / name / f)
    lines = [
        "# Libraries built into NonbigR-Runtime.exe",
        "",
        "Rust crates from crates.io in the program (64-bit Windows, normal dependencies), from the",
        "runtime's Cargo.lock. Each one's license files are in LICENSES/<name>-<version>/. The C++",
        "D3D12 Memory Allocator and the sharpen shader are in LICENSES/ under their own names.",
        "",
        "| Crate | Version | License | Source |",
        "|---|---|---|---|",
    ]
    without = []
    for c in crates:
        folder = lic / "LICENSES" / f"{c['name']}-{c['version']}"
        if c["files"]:
            folder.mkdir()
            for f in c["files"]:
                shutil.copyfile(f, folder / f.name)
        else:
            without.append(f"{c['name']} {c['version']}")
        lines.append(f"| {c['name']} | {c['version']} | {c['license'] or 'not said'} | {c['repository']} |")
    if without:
        raise PackageError("no license file in: " + ", ".join(without) + " (add its license text by hand before shipping)")
    (lic / "RUST_CRATES.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def copy_template(stage: Path, runtime_src: Path) -> None:
    for src in sorted(TEMPLATE.rglob("*")):
        if src.is_dir():
            continue
        dst = stage / src.relative_to(TEMPLATE)
        dst.parent.mkdir(parents=True, exist_ok=True)
        data = src.read_bytes()
        if src.suffix.lower() in CRLF:
            data = data.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
        dst.write_bytes(data)
    shutil.copyfile(runtime_src / "nonbigr.example.toml", stage / "config" / "nonbigr.example.toml")
    shutil.copyfile(REPO / "CHANGELOG.md", stage / "CHANGELOG.md")


def files_of(folder: Path) -> list[str]:
    return sorted(p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file())


def write_sums(stage: Path) -> None:
    lines = [f"{sha256(stage / name)} *{name}" for name in files_of(stage) if name != "SHA256SUMS.txt"]
    (stage / "SHA256SUMS.txt").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


def build(runtime: Path, runtime_src: Path, version: str, out: Path, crates: list[dict] | None = None) -> Path:
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?", version):
        raise PackageError(f"version {version!r} is not like 1.0.0 or 1.0.0-rc.1")
    check_runtime(runtime)
    if not (runtime_src / "Cargo.lock").is_file():
        raise PackageError(f"{runtime_src} is not the runtime's source tree (no Cargo.lock)")
    name = f"NonbigR-{version}-win64"
    out.mkdir(parents=True, exist_ok=True)
    zip_path = out / f"{name}.zip"
    if zip_path.exists():
        raise PackageError(f"{zip_path} is there already: move or delete it first")
    crates = crates_in(runtime_src) if crates is None else crates
    with tempfile.TemporaryDirectory(prefix="nonbigr-package-") as tmp:
        stage = Path(tmp) / name
        stage.mkdir()
        copy_template(stage, runtime_src)
        shutil.copyfile(runtime, stage / RUNTIME_NAME)
        write_licenses(stage, runtime_src, crates)
        for rel in files_of(stage):
            if rel.lower().endswith(TEXT) and user_paths((stage / rel).read_bytes()):
                raise PackageError(f"{rel} names a user folder")
        write_sums(stage)
        missing = [r for r in REQUIRED if not (stage / r).is_file()]
        if missing:
            raise PackageError("missing from the package: " + ", ".join(missing))
        partial = zip_path.with_suffix(".zip.part")
        with zipfile.ZipFile(partial, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for rel in files_of(stage):
                z.write(stage / rel, f"{name}/{rel}")
        os.replace(partial, zip_path)
    (out / f"{name}.zip.sha256").write_text(f"{sha256(zip_path)} *{zip_path.name}\n", encoding="utf-8", newline="\n")
    return zip_path


def run_bat(folder: Path, bat: str) -> tuple[int, str]:
    """Runs a batch file of a test copy (never one holding the real runtime)."""
    runtime = folder / RUNTIME_NAME
    if runtime.is_file() and runtime.read_bytes()[:2] == b"MZ":
        raise PackageError(f"refusing to run {bat} beside a real program: {runtime}")
    env = dict(os.environ, NONBIGR_NO_PAUSE="1")
    env.pop("NONBIGR_CONFIG", None)
    # `.\` names this folder: with NoDefaultCurrentDirectoryInExePath set, cmd does not look there.
    r = subprocess.run(["cmd", "/d", "/c", ".\\" + bat], cwd=folder, env=env, capture_output=True,
                       stdin=subprocess.DEVNULL, timeout=60)
    text = (r.stdout + r.stderr).decode("oem" if os.name == "nt" else "utf-8", errors="replace")
    return r.returncode, text


def verify(zip_path: Path, report: list[str] | None = None) -> list[str]:
    """Checks a ZIP; returns what was checked, raises PackageError on the first problem."""
    done = [] if report is None else report
    with zipfile.ZipFile(zip_path) as z:
        names = z.namelist()
        tops = {n.split("/", 1)[0] for n in names}
        if len(tops) != 1:
            raise PackageError(f"the ZIP should hold one folder, it holds {sorted(tops)}")
        top = tops.pop()
        for n in names:
            parts = n.split("/")
            if n.startswith("/") or "\\" in n or ":" in n or ".." in parts:
                raise PackageError(f"unsafe name in the ZIP: {n!r}")
        bad = z.testzip()
        if bad:
            raise PackageError(f"{bad} is damaged in the ZIP")
        done.append(f"{len(names)} entries, one folder ({top}), no unsafe names, CRCs good")
        side = zip_path.with_name(zip_path.name + ".sha256")
        if side.is_file():
            want = side.read_text(encoding="utf-8").split()[0]
            if want != sha256(zip_path):
                raise PackageError(f"{side.name} does not match the ZIP")
            done.append(f"the ZIP matches {side.name}")
        with tempfile.TemporaryDirectory(prefix="nonbigr zip check \u00e4\u00f6 ") as tmp:
            root = Path(tmp)
            z.extractall(root)
            folder = root / top
            done.append(f"extracted to a path with spaces and non-ASCII letters: {folder.name}")
            done.extend(check_folder(folder))
    return done


def check_folder(folder: Path) -> list[str]:
    done = []
    missing = [r for r in REQUIRED if not (folder / r).is_file()]
    if missing:
        raise PackageError("missing: " + ", ".join(missing))
    sums = {}
    for line in (folder / "SHA256SUMS.txt").read_text(encoding="utf-8").splitlines():
        digest, name = line.split(" *", 1)
        sums[name] = digest
    present = set(files_of(folder)) - {"SHA256SUMS.txt"}
    if set(sums) != present:
        raise PackageError(f"SHA256SUMS.txt and the files differ: not listed {sorted(present - set(sums))}, "
                           f"listed but missing {sorted(set(sums) - present)}")
    for name, digest in sums.items():
        if sha256(folder / name) != digest:
            raise PackageError(f"{name} does not match SHA256SUMS.txt")
    done.append(f"{len(sums)} files match SHA256SUMS.txt, none missing or extra")
    for bat in ("Start.bat", "Diagnose.bat"):
        if b"\r\n" not in (folder / bat).read_bytes() or b"\n" in (folder / bat).read_bytes().replace(b"\r\n", b""):
            raise PackageError(f"{bat} does not have CRLF line ends")
    done.append("Start.bat and Diagnose.bat have CRLF line ends")
    lic = folder / "licenses"
    if (lic / "LICENSE-GPL-3.0.txt").read_text(encoding="utf-8").find("GNU GENERAL PUBLIC LICENSE") < 0:
        raise PackageError("licenses/LICENSE-GPL-3.0.txt is not the GPL")
    listed = [l for l in (lic / "RUST_CRATES.md").read_text(encoding="utf-8").splitlines() if l.startswith("| ") and not l.startswith("| Crate")]
    for row in listed:
        name, version = [c.strip() for c in row.strip("|").split("|")[:2]]
        if not any((lic / "LICENSES" / f"{name}-{version}").glob("*")):
            raise PackageError(f"no license file for {name} {version}")
    done.append(f"licenses: the GPL, THIRD_PARTY.md, {len(listed)} crates each with its license files")
    for rel in files_of(folder):
        if rel.lower().endswith(TEXT) and user_paths((folder / rel).read_bytes()):
            raise PackageError(f"{rel} names a user folder")
    if user_paths((folder / RUNTIME_NAME).read_bytes()):
        raise PackageError(f"{RUNTIME_NAME} names a user folder")
    done.append("no file names a user folder")
    done.extend(check_scripts(folder))
    return done


def check_scripts(folder: Path) -> list[str]:
    """Start.bat and Diagnose.bat where they must stop before starting anything, in copies of
    the folder moved to a path with spaces, '&', parentheses and non-ASCII letters."""
    done = []
    with tempfile.TemporaryDirectory(prefix="nonbigr moved ") as tmp:
        moved = Path(tmp) / "Spiele & Mods (\u00e9t\u00e9) \u65e5\u672c"
        shutil.copytree(folder, moved, ignore=shutil.ignore_patterns(RUNTIME_NAME))
        for bat in ("Start.bat", "Diagnose.bat"):
            rc, text = run_bat(moved, bat)
            if rc != 2 or "NonbigR-Runtime.exe is not in" not in text:
                raise PackageError(f"{bat} without the runtime: exit {rc}, said:\n{text}")
        done.append("Start.bat and Diagnose.bat without NonbigR-Runtime.exe: exit code 2 and the file named, "
                    "in a moved folder whose path has spaces, '&', parentheses and non-ASCII letters")
        (moved / RUNTIME_NAME).write_bytes(b"a text file, not a program\r\n")
        (moved / "licenses" / "THIRD_PARTY.md").unlink()
        rc, text = run_bat(moved, "Start.bat")
        if rc != 2 or "is incomplete" not in text:
            raise PackageError(f"Start.bat with licenses/THIRD_PARTY.md missing: exit {rc}, said:\n{text}")
        done.append("Start.bat in an incomplete folder (licenses/THIRD_PARTY.md missing): exit code 2, nothing started")
    return done


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="command", required=True)
    b = sub.add_parser("build")
    b.add_argument("--runtime", type=Path, required=True)
    b.add_argument("--runtime-src", type=Path, required=True)
    b.add_argument("--version", required=True)
    b.add_argument("--out", type=Path, default=REPO / "dist")
    v = sub.add_parser("verify")
    v.add_argument("zip", type=Path)
    a = ap.parse_args(argv)
    try:
        if a.command == "build":
            z = build(a.runtime, a.runtime_src, a.version, a.out)
            print(f"built {z}")
            for line in verify(z):
                print(f"  ok: {line}")
        else:
            for line in verify(a.zip):
                print(f"ok: {line}")
    except PackageError as e:
        print(f"package_zip: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
