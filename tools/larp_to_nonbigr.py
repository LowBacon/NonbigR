"""Rename the larp tree in the current directory to NonbigR's runtime.

- folders and files: apps/larp -> apps/nonbigr-runtime, crates/larp-* -> crates/nonbigr-*,
  .larp-root -> .nonbigr-root;
- the app's package and program: larp -> nonbigr-runtime (nonbigr-runtime.exe);
- LARP -> NONBIGR, Larp -> NonbigR, larp -> nonbigr everywhere else;
- kept as they are: the names and links of other projects (gamingwithhomie/larp and the other
  forks), so the credits still point at the people whose work this is.
Run from the worktree root with git available.
"""
import os
import re
import subprocess

KEEP = [
    'github.com/gamingwithhomie/larp', 'gamingwithhomie/larp', 'larpcity/larp', 'larp-amd-linux',
    'larp-amd', 'larp-linux', 'VIda-LARP', 'CNF-Larp', 'stock-original',
]


def git(*args):
    return subprocess.run(['git', *args], check=True, capture_output=True, text=True).stdout


def new_path(p):
    p = re.sub(r'(^|/)apps/larp(/|$)', r'\1apps/nonbigr-runtime\2', p)
    return p.replace('larp', 'nonbigr').replace('LARP', 'NONBIGR').replace('Larp', 'NonbigR')


def text(s):
    held = {}
    for i, k in enumerate(KEEP):
        token = f'\x00KEEP{i}\x00'
        held[token] = k
        s = s.replace(k, token)
    s = re.sub(r'(?m)^name = "larp"(\r?)$', r'name = "nonbigr-runtime"\1', s)
    s = re.sub(r'apps([/\\]+)larp\b(?!-)', r'apps\1nonbigr-runtime', s)
    s = re.sub(r'\blarp\.exe\b', 'nonbigr-runtime.exe', s)
    s = s.replace('CARGO_BIN_EXE_larp', 'CARGO_BIN_EXE_nonbigr-runtime')
    s = re.sub(r'(-p|--package|--bin)( +)larp\b(?!-)', r'\1\2nonbigr-runtime', s)
    s = re.sub(r'(target[/\\]+(?:release|debug)[/\\]+)larp\b(?![-.])', r'\1nonbigr-runtime', s)
    s = s.replace('LARP', 'NONBIGR').replace('Larp', 'NonbigR').replace('larp', 'nonbigr')
    for token, k in held.items():
        s = s.replace(token, k)
    return s


def main():
    files = [f for f in git('ls-files', '-z').split('\0') if f]
    for f in files:
        try:
            raw = open(f, 'rb').read()
        except (IsADirectoryError, FileNotFoundError):
            continue
        try:
            s = raw.decode('utf-8')
        except UnicodeDecodeError:
            continue
        t = text(s)
        if t != s:
            open(f, 'wb').write(t.encode('utf-8'))
    for f in files:
        n = new_path(f)
        if n != f:
            os.makedirs(os.path.dirname(n) or '.', exist_ok=True)
            subprocess.run(['git', 'mv', f, n], check=True)
    for f in files:
        d = os.path.dirname(f)
        while d and os.path.isdir(d) and not os.listdir(d):
            os.rmdir(d)
            d = os.path.dirname(d)


if __name__ == '__main__':
    main()
