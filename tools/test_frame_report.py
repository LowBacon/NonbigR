"""Tests of tools/frame_report.py on a made-up log in the runtime's own line format."""
import contextlib
import io
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import frame_report  # noqa: E402

ESC = "\x1b[2m"


def line(t: str, module: str, text: str, level: str = "INFO") -> str:
    # As the runtime writes it to stderr: colour codes around the stamp and the level.
    return f"{ESC}2026-12-09T{t}Z\x1b[0m \x1b[32m {level}\x1b[0m {ESC}{module}:\x1b[0m {text}\n"


def fps(t: str, fps_: float, prep: float, draws: int, busy: int) -> str:
    ms = 1000 / fps_
    return line(t, "nonbigr_gpu::host",
                f"{fps_} fps, {ms:.1f} ms/frame ({prep} ms preparing: copies 0.4 ms 0.4 MB; 0.0 ms on the GPU; "
                f"0.0 ms copying back 0.0 MB), {draws} draws/frame; dropped per frame: 0 without a host pipeline "
                f"(0 being made), 0 indirect executions; the card about {busy}% busy")


def times(t: str, p99: float, longest: float, over50: int) -> str:
    return line(t, "nonbigr_gpu::host",
                f"times between presents over 150 frames: shortest 2.5 ms, median 33.3, 95th percentile 36.1, "
                f"99th {p99}, longest {longest}; change from one to the next: median 0.5 ms, 95th percentile 30.3, "
                f"largest 256.7; over 33.3 ms 60, over 50 ms {over50}, over 100 ms 0")


def card(t: str, frames: int, gfx: float, kinds: list[tuple[str, float, float, float]]) -> str:
    # As cardzones::report writes it (the Rust format string, joined).
    heaviest = "; ".join(f"{name} {ms:.3f} ({n:.1f}, {longest:.3f})" for name, ms, n, longest in kinds)
    return line(t, "nonbigr_gpu::cardzones",
                f"the card's time by what ran (NONBIGR_CARD_TIMES), per frame over {frames} frames: graphics queue "
                f"{gfx:.2f} ms in 40 kinds, compute queue 3.50 ms in 12 kinds, 0.0 marks not taken (list full); the "
                f"heaviest as ms a frame (stretches a frame, the longest stretch in ms): {heaviest}; the draws of all "
                f"pipelines by their last stage's program (the pixel program where there is one), the heaviest thirty "
                f"of 900 as ms a frame: pixel 1234abcd 1.500; pixel 5678ef01 0.900")


def inside(t: str, frames: int) -> str:
    return line(t, "nonbigr_gpu::framewaits",
                f"the title's frame in the layer (NONBIGR_CARD_TIMES), per frame over {frames} frames: its calls as ms "
                f"inside (calls a frame, the longest in ms): ExecuteCommandLists 3.10 (40.0, 1.20); Present 0.80 (1.0, "
                f"4.00); of the waits for a frame event 0.9 a frame slept, 2.50 ms; from the title's signal of a fence "
                f"to the fence's value: none signalled")


LOG = "".join([
    line("18:00:00.000000", "nonbigr_gpu::frame", "frame interval: asked by the title interval=16.667ms"),
    line("18:00:00.100000", "nonbigr_gpu::dlssfg",
         "DLSS frame generation: on, 1 generated to each frame of the title (2x) generated_each=1"),
    times("18:00:04.999500", 20.0, 25.0, 0),
    fps("18:00:05.000000", 60.0, 0.2, 15, 20),  # the menu
    times("18:00:09.999500", 40.0, 45.0, 1),
    fps("18:00:10.000000", 36.0, 4.0, 3000, 99),
    card("18:00:10.000100", 180, 26.0, [("draws: vertex aa + pixel bb", 4.0, 2.0, 1.0),
                                        ("between lists: a submission sent and not begun, after x (compute queue)",
                                         2.0, 30.0, 0.5)]),
    inside("18:00:10.000200", 180),
    card("18:00:05.000100", 300, 1.0, [("draws: menu", 0.5, 1.0, 0.1)]),  # beside the menu line: left out
    times("18:00:14.999500", 41.0, 60.0, 2),
    fps("18:00:15.000000", 34.0, 5.0, 3500, 100),
    line("18:00:15.000020", "nonbigr_gpu::host",
         "the card's clock per frame: nothing of ours queued 0.2 ms (the card about 99% busy by this count), 0.1 ms of "
         "that while the submitting thread was working (the card idle behind us), the rest while the title had not "
         "submitted; the submitting thread stood waiting for the card 1.5 ms; both host queues had something of ours "
         "to run, neither standing at a wait for the other, 12.0 ms; standing at a wait for the other queue: the "
         "graphics queue 9.5 ms, the compute queue 4.0 ms"),
    line("18:00:15.000030", "nonbigr_gpu::hostmem",
         "the layer's memory on the host device, MB: on the card 5000: streamed textures 3000 (kept mip textures 200), "
         "title memory copies 1200, bind scratch, tables 300; free in the layer's heaps there 400 (of it in the "
         "streamed textures' heaps 350); in the PC's memory 900: upload, staging 900; free in the layer's heaps there 0"),
    line("18:00:15.000050", "nonbigr_gpu::dlssfg", "frame generation DLSS 2x: 68.2 frames shown a second for 34.1 of the title's"),
    card("18:00:15.000100", 170, 27.0, [("draws: vertex aa + pixel bb", 6.0, 2.0, 2.0)]),
    line("18:00:16.000000", "nonbigr_gpu::host",
         "card memory, the system's count: the card's own in use 9047 MB of a budget of 10635 MB, "
         "the PC's shared with the card in use 311 MB of 15579 MB"),
    times("18:00:19.999500", 60.0, 90.0, 5),
    fps("18:00:20.000000", 22.0, 12.0, 9000, 80),
    line("18:00:21.000000", "nonbigr_gpu::regions", "something went wrong", level="ERROR"),
    line("18:00:22.000000", "nonbigr_gpu::host",
         "frames since the start: 1000, 40.0 fps on average; 1% low 10.0 fps (100.0 ms), "
         "0.1% low 2.0 fps (500.0 ms), longest 900 ms; over 33.3 ms 10, over 50 ms 5, over 100 ms 1"),
])


class FrameReport(unittest.TestCase):
    def setUp(self):
        fd, self.path = tempfile.mkstemp(suffix=".log")
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            f.write(LOG)

    def tearDown(self):
        os.remove(self.path)

    def test_reads_every_kind_of_line(self):
        log = frame_report.read(self.path)
        self.assertEqual(len(log.samples), 4)
        self.assertEqual(len(log.times), 4)
        self.assertEqual(log.samples[1].draws, 3000)
        self.assertEqual(log.samples[1].busy, 99)
        self.assertEqual(log.samples[1].fg, "on 2x")
        self.assertAlmostEqual(log.samples[1].cap_ms, 16.667)
        self.assertEqual(log.vram[0][1:], (9047, 10635))
        self.assertEqual(log.levels["ERROR"], 1)
        self.assertIn("frames since the start: 1000", log.tally)

    def test_world_figures_leave_the_menu_out(self):
        r = frame_report.summarize(frame_report.read(self.path), 2000, 0)
        self.assertEqual(r["world_samples"], 3)
        self.assertEqual(r["native_fps"]["median"], 34.0)
        self.assertEqual(r["frame_cap_fps"], [60.0])
        self.assertEqual(r["frame_generation"], ["on 2x"])
        # The frame-time windows paired with the three world lines only.
        self.assertEqual(r["frame_times_ms"]["windows"], 3)
        self.assertEqual(r["frame_times_ms"]["worst_p99"], 60.0)
        self.assertEqual(r["frame_times_ms"]["over_50ms"], 8)
        bands = {b["draws"]: b for b in r["by_draws"]}
        self.assertEqual(bands["2,000-4,000"]["samples"], 2)
        self.assertEqual(bands["8,000-10,000"]["fps"], 22.0)
        self.assertFalse(bands["under 2,000"]["world"])
        self.assertEqual(r["warnings_by_module"], {"ERROR nonbigr_gpu::regions": 1})

    def test_card_times_are_weighted_by_frames_and_world_only(self):
        log = frame_report.read(self.path)
        self.assertEqual(len(log.card), 3)
        self.assertEqual(len(log.inside), 1)
        ct = frame_report.summarize(log, 2000, 0)["card_times"]
        self.assertEqual(ct["lines"], 2)
        self.assertEqual(ct["frames"], 350)
        self.assertEqual(ct["graphics_queue_ms"], round((26.0 * 180 + 27.0 * 170) / 350, 2))
        top = ct["heaviest"][0]
        self.assertEqual(top["name"], "draws: vertex aa + pixel bb")
        self.assertEqual(top["ms_per_frame"], round((4.0 * 180 + 6.0 * 170) / 350, 3))
        self.assertEqual(top["longest_ms"], 2.0)
        names = [x["name"] for x in ct["heaviest"]]
        self.assertIn("between lists: a submission sent and not begun, after x (compute queue)", names)
        self.assertNotIn("draws: menu", names)
        self.assertEqual([x["name"] for x in ct["title_calls"]], ["ExecuteCommandLists", "Present"])

    def test_frames_shown_by_frame_generation_stay_apart(self):
        r = frame_report.summarize(frame_report.read(self.path), 2000, 0)
        self.assertEqual(r["native_fps"]["median"], 34.0)
        self.assertEqual(r["shown_fps_with_frame_generation"],
                         {"samples": 1, "median": 68.2, "lowest_5s": 68.2, "title_fps_median": 34.1})
        self.assertIn("frames shown a second with frame generation: median 68.2", frame_report.text_report(r))

    def test_card_clock_says_where_a_busy_card_waits(self):
        cc = frame_report.summarize(frame_report.read(self.path), 2000, 0)["card_clock_ms"]
        self.assertEqual(cc, {"samples": 1, "nothing_queued": 0.2, "submitting_thread_stood": 1.5,
                              "both_queues_working": 12.0, "graphics_waits_for_compute": 9.5,
                              "compute_waits_for_graphics": 4.0})

    def test_card_memory_by_pool_and_drift(self):
        r = frame_report.summarize(frame_report.read(self.path), 2000, 0)
        pg = r["card_memory_pools"]
        self.assertEqual(pg["last_pools"], {"streamed textures": 3000, "title memory copies": 1200,
                                            "bind scratch, tables": 300})
        self.assertEqual((pg["last_mb"], pg["last_free_mb"], pg["passed_budget_at_utc"]), (5000, 400, []))
        self.assertEqual(len(r["drift"]), 1)
        self.assertEqual(r["drift"][0]["fps_at_drift_band"], 35.0)
        self.assertIn("the layer's card memory by pool (1 account lines)", frame_report.text_report(r))

    def test_skip_leaves_the_start_of_the_world_out(self):
        r = frame_report.summarize(frame_report.read(self.path), 2000, 6)
        self.assertEqual(r["world_samples"], 1)
        self.assertEqual(r["native_fps"]["median"], 22.0)

    def test_compare_and_json(self):
        out = self.path + ".json"
        try:
            with contextlib.redirect_stdout(io.StringIO()) as shown:
                self.assertEqual(frame_report.main([self.path, self.path, "--json", out]), 0)
            self.assertIn("| 8,000-10,000 | 1 | 22 | 12 | 1 | 22 | 12 | 80 | 80 |", shown.getvalue())
            with open(out, encoding="utf-8") as f:
                both = json.load(f)
            self.assertEqual(len(both), 2)
            self.assertEqual(both[0]["by_draws"], both[1]["by_draws"])
        finally:
            if os.path.exists(out):
                os.remove(out)


if __name__ == "__main__":
    unittest.main()
