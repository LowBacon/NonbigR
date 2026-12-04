# NonbigR on VIctory-NVIDIA

The runtime is **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**
(pepezin-ai / trustno1-coder, GPL-3.0-or-later), on **[foxhound](https://github.com/readmet3xt-lab/foxhound)**
by readmet3xt-lab, on Marvisak's VIctory, with NonbigR's additions on top.

| Patch | Base | Commit list | Status |
|---|---|---|---|
| `nonbigr-on-victory-nvidia-5fabb46e.patch` | VIctory-NVIDIA `5fabb46e` (2026-11-30) | `COMMITS-5fabb46e.txt` (44 commits, 48 files) | current |

Earlier patches (for the bases of NonbigR 0.1 to 0.4.4) are in the repository's history.

The patch is everything the project adds to its base (`git diff 5fabb46e <last commit>`). It was
checked with `git apply --check` on a clean `5fabb46e` (41 commits) and to reverse cleanly on the
branch's last commit (42 commits), 2026-12-02. With the first 41 commits the runtime's tests pass
(victory-gpu 1,136, victory-shader 541, victory 93; release build, Windows; one watch test,
`a_late_fault_leaves_the_guard_taken_since`, failed once in a full parallel run and passed 8 of 8
alone: it shares global state with other tests). The 42nd commit (the hardware ray tracing
cache's cap) was checked with the hardware ray tracing tests only: 26 passed, among them its two
new ones. With all 43 (the 43rd: `VICTORY_FORCE_PRESSURE` from Arbor-mix, off by default, and a
`submission_wake` benchmark), 2026-12-03: victory-gpu's tests pass, 1,138 (release build without
LTO, Windows), and the patch reverses cleanly on the branch's last commit. With all 44 (the 44th:
`VICTORY_PORT_L0` from Arbor-mix, off by default), 2026-12-03: victory-gpu 1,140 passed and
victory-hle 473 passed (release build without LTO, Windows), and the patch reverses cleanly on the
branch's last commit. None of the changes
above is measured in the game yet: see [ENGINEERING_STATUS.md](../../ENGINEERING_STATUS.md).

Upstream note: since 2026-12-01 GitHub answers HTTP 451 for VIctory-NVIDIA and VIctory, so the clone
below may not work; the base commit `5fabb46e` is needed to apply the patch. Authors of the ported
pull requests: [THIRD_PARTY.md](../../THIRD_PARTY.md).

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

- **Refreshes of the title's memory (the CPU limit):**
  - a copy into title memory flushes only the pending refreshes over it (`VICTORY_SCOPED_FLUSH`, on);
  - ported pull requests: no-op refreshes dropped early (#4774), a submission's guards in one go
    (#4876), refreshes inside a run left out and a 2 MiB asking gap (#4877), fills split by bytes and
    fewer journal writes (#4757), copy-back only of aliased sub-ranges (#4775), lock-free lookups
    (#4837, in part), the write watch asked on several threads (#4576, `VICTORY_SUBMIT_PARALLEL`, off);
  - the view heap pass's pool takes half the hardware threads, 4 to 8 (from #4875).
- **Hardware ray tracing:** top levels name only submitted bottom levels (#4337), F1 RAY TRACING uses
  the RT cores (#4693), less CPU per build (#4144), shader writes left on the card under hardware RT
  when asked (#4759, `VICTORY_HWRT_WC_NO_BACK`, off).
- **Memory:** the pipeline library's file pages let go once (#4920, `VICTORY_LIBRARY_TRIM=once`, off).
- **Lighting:** the reflections fill and sky level (#4347), four ambient fixes re-landed (#4535); the
  miss program is kept only with the reflection estimate on (NonbigR).
- **D3D12 state:** a draw moves its depth texture back after a shader read left it in the shader-read
  state (25,322 debug-layer errors in one run); a copy recorded at its place moves its destination
  back to COMMON (`VICTORY_PLACE_SETTLE`, on; aimed at 68,451 more).
- **Build:** the translator's build script finds its sources after a folder rename (the shader cache
  key had stopped changing).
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
