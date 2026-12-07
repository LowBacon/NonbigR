"""Tests of tools/package_zip.py with a stand-in runtime (a text file holding NonbigR's markers,
never run) and a stand-in runtime tree. Run: python -m unittest tools/test_package_zip.py"""

import shutil
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import package_zip as pz  # noqa: E402

GPL = "                    GNU GENERAL PUBLIC LICENSE\n                       Version 3, 29 June 2007\n"


class Package(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="nonbigr package test "))
        self.runtime = self.tmp / "nonbigr-runtime.exe"
        self.runtime.write_bytes(b"stand-in, " + b" ".join(pz.MARKERS))
        src = self.tmp / "src"
        (src / "crates/nonbigr-gpu/d3d12ma").mkdir(parents=True)
        (src / "crates/nonbigr-gpu/src/sharpen").mkdir(parents=True)
        (src / "LICENSE").write_text(GPL)
        (src / "Cargo.lock").write_text("# lock\n")
        (src / "nonbigr.example.toml").write_text("[paths]\n")
        (src / "crates/nonbigr-gpu/d3d12ma/LICENSE.txt").write_text("MIT\n")
        (src / "crates/nonbigr-gpu/d3d12ma/NOTICES.txt").write_text("notices\n")
        (src / "crates/nonbigr-gpu/src/sharpen/LICENSE").write_text("MIT\n")
        crate = self.tmp / "registry/itoa-1.0.0"
        crate.mkdir(parents=True)
        (crate / "LICENSE-MIT").write_text("MIT\n")
        (crate / "LICENSE-APACHE").write_text("Apache\n")
        self.src = src
        self.crates = [{"name": "itoa", "version": "1.0.0", "license": "MIT OR Apache-2.0", "repository": "",
                        "files": sorted(crate.iterdir())}]
        self.out = self.tmp / "out"

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def build(self, version="1.0.0"):
        return pz.build(self.runtime, self.src, version, self.out, crates=self.crates)

    def test_a_built_zip_verifies(self):
        z = self.build()
        self.assertEqual(z.name, "NonbigR-1.0.0-win64.zip")
        done = pz.verify(z)
        self.assertTrue(any("match SHA256SUMS.txt" in d for d in done), done)
        self.assertTrue(any("exit code 2" in d for d in done), done)
        with zipfile.ZipFile(z) as f:
            names = set(f.namelist())
        for r in pz.REQUIRED:
            self.assertIn(f"NonbigR-1.0.0-win64/{r}", names)
        self.assertIn("NonbigR-1.0.0-win64/licenses/LICENSES/itoa-1.0.0/LICENSE-MIT", names)

    def test_not_nonbigrs_runtime_is_refused(self):
        self.runtime.write_bytes(b"MZ some other build")
        with self.assertRaisesRegex(pz.PackageError, "not NonbigR's runtime"):
            self.build()

    def test_a_runtime_naming_a_user_folder_is_refused(self):
        self.runtime.write_bytes(self.runtime.read_bytes() + rb" C:\Users\someone\.cargo\registry\src\x.rs")
        with self.assertRaisesRegex(pz.PackageError, "names a user folder"):
            self.build()

    def test_windows_own_profiles_are_not_people(self):
        self.assertEqual(pz.user_paths(rb"C:\Users\Public\Documents\x C:\Users\Default\y"), 0)
        self.assertEqual(pz.user_paths(rb"c:/users/someone/x"), 1)

    def test_a_crate_without_a_license_file_stops_the_build(self):
        self.crates[0]["files"] = []
        with self.assertRaisesRegex(pz.PackageError, "no license file in: itoa 1.0.0"):
            self.build()

    def test_an_existing_zip_is_not_overwritten(self):
        self.build()
        with self.assertRaisesRegex(pz.PackageError, "there already"):
            self.build()

    def test_a_bad_version_is_refused(self):
        with self.assertRaisesRegex(pz.PackageError, "not like"):
            self.build("v1")

    def rewrite(self, z, change):
        """A copy of the ZIP with `change(name, data)` applied to every entry (None drops it)."""
        bad = z.with_name("bad.zip")
        with zipfile.ZipFile(z) as src, zipfile.ZipFile(bad, "w") as dst:
            for info in src.infolist():
                out = change(info.filename, src.read(info))
                if out is not None:
                    dst.writestr(out[0], out[1])
        return bad

    def test_a_changed_file_fails_verify(self):
        z = self.build()
        bad = self.rewrite(z, lambda n, d: (n, d + b"x") if n.endswith("README.txt") and "/logs/" not in n else (n, d))
        with self.assertRaisesRegex(pz.PackageError, "README.txt does not match"):
            pz.verify(bad)

    def test_an_extra_or_missing_file_fails_verify(self):
        z = self.build()
        extra = self.rewrite(z, lambda n, d: (n, d))
        with zipfile.ZipFile(extra, "a") as f:
            f.writestr("NonbigR-1.0.0-win64/extra.dll", b"x")
        with self.assertRaisesRegex(pz.PackageError, "not listed"):
            pz.verify(extra)
        dropped = self.rewrite(z, lambda n, d: None if n.endswith("CHANGELOG.md") else (n, d))
        with self.assertRaisesRegex(pz.PackageError, "missing: CHANGELOG.md"):
            pz.verify(dropped)

    def test_unsafe_names_fail_verify(self):
        z = self.build()
        bad = self.rewrite(z, lambda n, d: (n, d))
        with zipfile.ZipFile(bad, "a") as f:
            f.writestr("NonbigR-1.0.0-win64/../evil.bat", b"x")
        with self.assertRaisesRegex(pz.PackageError, "unsafe name"):
            pz.verify(bad)

    def test_lf_only_batch_files_fail_verify(self):
        z = self.build()
        bad = self.rewrite(z, lambda n, d: (n, d.replace(b"\r\n", b"\n")) if n.endswith("Start.bat") else (n, d))
        # The sums are of the CRLF file, so fix them to reach the line-end check itself.
        with tempfile.TemporaryDirectory() as t:
            with zipfile.ZipFile(bad) as f:
                f.extractall(t)
            folder = Path(t) / "NonbigR-1.0.0-win64"
            pz.write_sums(folder)
            with self.assertRaisesRegex(pz.PackageError, "CRLF"):
                pz.check_folder(folder)

    def test_scripts_are_never_run_beside_a_real_program(self):
        folder = self.tmp / "with program"
        folder.mkdir()
        (folder / pz.RUNTIME_NAME).write_bytes(b"MZ\x90\x00")
        with self.assertRaisesRegex(pz.PackageError, "refusing"):
            pz.run_bat(folder, "Start.bat")


if __name__ == "__main__":
    unittest.main()
