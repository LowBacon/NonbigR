"""Rename the Darner tree in the current directory to NonbigR's runtime.

- folders and files: apps/darner -> apps/nonbigr-runtime, crates/darner-* -> crates/nonbigr-*,
  Play-Darner.cmd -> Play-NonbigR.cmd, .darner-root, darner.example.toml (Darner's logo is kept);
- the app's package and program: darner -> nonbigr-runtime (nonbigr-runtime.exe);
- DARNER -> NONBIGR, darner -> nonbigr everywhere; Darner -> NonbigR outside the Markdown files
  (there Darner stays the upstream project's name);
- kept as they are: "BUILT ON DARNER" (the credit in the F1 menu), darner-logo.png, TrustNo1/Darner,
  and everything under reference/ (other projects' sources).
Run from the worktree root with git available.
"""
import re
import subprocess

KEEP = ['BUILT ON DARNER', 'darner-logo.png', 'TrustNo1/Darner', 'TRUSTNO1/DARNER']


def git(*args):
    return subprocess.run(['git', *args], check=True, capture_output=True, text=True).stdout


def new_path(p):
    if p.endswith('darner-logo.png'):
        return p
    p = re.sub(r'(^|/)apps/darner(/|$)', r'\1apps/nonbigr-runtime\2', p)
    p = p.replace('Play-Darner', 'Play-NonbigR')
    return p.replace('darner', 'nonbigr')


def text(s, markdown):
    held = {}
    for i, k in enumerate(KEEP):
        token = f'\x00KEEP{i}\x00'
        held[token] = k
        s = s.replace(k, token)
    # The app: package, program, folder, Cargo's test-binary variable.
    s = re.sub(r'(?m)^name = "darner"$', 'name = "nonbigr-runtime"', s)
    s = re.sub(r'apps([/\\]+)darner\b(?!-)', r'apps\1nonbigr-runtime', s)
    s = re.sub(r'\bdarner\.exe\b', 'nonbigr-runtime.exe', s)
    s = re.sub(r'(?i)\bPlay-Darner\b', 'Play-NonbigR', s)
    s = s.replace('CARGO_BIN_EXE_darner', 'CARGO_BIN_EXE_nonbigr-runtime')
    s = re.sub(r'(-p|--package|--bin)( +)darner\b(?!-)', r'\1\2nonbigr-runtime', s)
    s = re.sub(r'(target[/\\]+(?:release|debug)[/\\]+)darner\b(?![-.])', r'\1nonbigr-runtime', s)
    s = s.replace('DARNER', 'NONBIGR').replace('darner', 'nonbigr')
    if not markdown:
        s = s.replace('Darner', 'NonbigR')
    for token, k in held.items():
        s = s.replace(token, k)
    return s


def main():
    # reference/: other projects' sources kept for comparison (larp's), left as their authors wrote them.
    files = [f for f in git('ls-files', '-z').split('\0') if f and not f.startswith('reference/')]
    # Contents first (by the old paths), then the moves.
    for f in files:
        try:
            raw = open(f, 'rb').read()
        except (IsADirectoryError, FileNotFoundError):
            continue
        if b'\0' in raw[:8000]:
            continue  # binary
        try:
            s = raw.decode('utf-8')
        except UnicodeDecodeError:
            continue
        t = text(s, f.lower().endswith('.md'))
        if t != s:
            open(f, 'wb').write(t.encode('utf-8'))
    moved = 0
    for f in files:
        n = new_path(f)
        if n != f:
            import os
            os.makedirs(os.path.dirname(n) or '.', exist_ok=True)
            git('mv', f, n)
            moved += 1
    print('moved', moved)


main()
