# NonbigR on VIctory-NVIDIA

The runtime is **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**
(pepezin-ai / trustno1-coder, GPL-3.0-or-later), on **[foxhound](https://github.com/readmet3xt-lab/foxhound)**
by readmet3xt-lab, on Marvisak's VIctory, with NonbigR's additions on top.

| Patch | Base | Commit list | Status |
|---|---|---|---|
| `nonbigr-on-victory-nvidia-5fabb46e.patch` | VIctory-NVIDIA `5fabb46e` (2026-11-30) | `COMMITS-5fabb46e.txt` (18 commits, 35 files) | current |

Earlier patches (for the bases of NonbigR 0.1 to 0.4.4) are in the repository's history.

The patch is everything the project adds to its base (`git diff 5fabb46e <last commit>`). It was
checked with `git apply --check` on a clean `5fabb46e`.

## How to apply

```
git clone https://github.com/trustno1-coder/VIctory-NVIDIA
cd VIctory-NVIDIA
git checkout 5fabb46e
git apply path/to/nonbigr-on-victory-nvidia-5fabb46e.patch
cargo build --release -p victory
```

The patch applies only on its own base.

## What the patch adds

The commits are listed in `COMMITS-5fabb46e.txt`. In short:

- **Shader translator:**
  - every program of the title translates (a lane mask joined with a number is read as the number it is);
  - signature rows as the validator builds them.
- **GPU fix:** texture copies between block-compressed format families go through a buffer.
  This was the "host command list did not close" failure.
- **Preload:** a preload per set of shader-affecting settings, keyed by the translator's
  fingerprint and leaving out diagnostic switches.
- **AMD FidelityFX:** a stand-in for the title's upscaler (with AMD's PC files).
- **Audio:** an audio delay switch.
- **Builds:**
  - offline translate-and-validate tests;
  - a `profile` build;
  - A/B of card forwarding.
- **Branding:** NonbigR in the window title, messages, the program's name and the F1 menu.
