"""Make a folder that plays the game with NonbigR's runtime.

    python tools/assemble_play.py --tree <runtime tree> --package <upstream Windows package folder> --out <new folder>
        [--game-dir <game folder>] [--saves-from <a data folder to copy saves from>]

Takes, by copying (nothing is moved, nothing in the sources changes):
- from the runtime tree: target/release/nonbigr-runtime.exe and target/shader-replace (the
  replacement shaders its build.rs compiled from the same sources);
- from a larp package (its `Larp` folder, as larp's FULL ZIP extracts): bin/dlss, bin/fsr,
  bin/D3D12 and the Visual C++ runtime DLLs, which NonbigR does not ship itself;
- from this repository: packaging/play (Play-NonbigR.cmd, Play-NonbigR-SeriesS.cmd, options.ini,
  bin/launch.ps1).
With --saves-from, the saves of that data folder are copied into the new folder's data/ (only
into an empty or new data/). The game folder is only written into game-dir.txt, never touched.
Refuses an --out that exists and is not empty.
"""
import argparse
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
DLLS = ['msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll']


def fail(msg):
    sys.exit(f'assemble_play: {msg}')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--tree', required=True, type=Path)
    ap.add_argument('--package', '--larp', dest='larp', required=True, type=Path, help="larp package folder (holds bin\\dlss)")
    ap.add_argument('--out', required=True, type=Path)
    ap.add_argument('--game-dir', type=Path)
    ap.add_argument('--saves-from', type=Path)
    a = ap.parse_args()

    exe = a.tree / 'target' / 'release' / 'nonbigr-runtime.exe'
    shaders = a.tree / 'target' / 'shader-replace'
    if not exe.is_file():
        fail(f'no {exe}: build it first (cargo build --release -p nonbigr-runtime)')
    if not shaders.is_dir() or not any(shaders.glob('*.dxil')):
        fail(f'no compiled replacement shaders in {shaders} (build.rs writes them; it needs dxc.exe)')
    lbin = a.larp / 'bin'
    for d in ['dlss', 'fsr', 'D3D12']:
        if not (lbin / d).is_dir():
            fail(f'no {lbin / d}: --larp must be the Larp folder of larp\'s FULL package')
    if a.out.exists() and any(a.out.iterdir()):
        fail(f'{a.out} exists and is not empty')
    if a.game_dir and not (a.game_dir / 'game_scarlett_master.exe').is_file():
        fail(f'no game_scarlett_master.exe in {a.game_dir}')

    bin_ = a.out / 'bin'
    bin_.mkdir(parents=True)
    shutil.copy2(exe, bin_ / 'nonbigr-runtime.exe')
    shutil.copytree(shaders, bin_ / 'shader-replace')
    for d in ['dlss', 'fsr', 'D3D12']:
        shutil.copytree(lbin / d, bin_ / d)
    for dll in DLLS:
        if (lbin / dll).is_file():
            shutil.copy2(lbin / dll, bin_ / dll)
    play = HERE / 'packaging' / 'play'
    for f in play.rglob('*'):
        if f.is_file():
            to = a.out / f.relative_to(play)
            to.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(f, to)
    if a.game_dir:
        (a.out / 'game-dir.txt').write_text(str(a.game_dir) + '\n', encoding='utf-8')
    for d in ['cache', 'data', 'logs']:
        (a.out / d).mkdir(exist_ok=True)
    if a.saves_from:
        if not a.saves_from.is_dir():
            fail(f'no {a.saves_from}')
        shutil.copytree(a.saves_from, a.out / 'data', dirs_exist_ok=True)
    print(f'made {a.out}')


if __name__ == '__main__':
    main()
