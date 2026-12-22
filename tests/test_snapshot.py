"""Exercise the export and its standalone verifier in disposable consumer trees."""
import contextlib
import io
import runpy
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
snapshot = runpy.run_path(str(ROOT / "snapshot.py"))
checks = snapshot["checks"]


class Snapshot(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.dest = self.root / "crates/updater-6529"
        self.files = {name: (ROOT / name).read_bytes() for name in checks["FILES"]}
        self.files[checks["PIN"]] = checks["receipt"](self.files)

    def sync(self, write, rev="a" * 40):
        with contextlib.redirect_stdout(io.StringIO()):
            snapshot["sync"](self.root, write, self.files, rev, b"test lock")

    def test_workspace_and_stale_commit(self):
        (self.root / "Cargo.toml").touch()
        self.sync(True)
        self.sync(False)
        with self.assertRaises(SystemExit):
            self.sync(False, "b" * 40)
        (self.dest / "src/lib.rs").write_bytes(b"drift")
        with self.assertRaises(SystemExit):
            checks["verify"](self.dest)
        self.sync(True)
        for name in ("build.rs", "src/new.rs", "Cargo.lock", "tests/old.rs"):
            path = self.dest / name
            path.touch()
            with self.assertRaises(SystemExit):
                self.sync(True)
            path.unlink()

    def test_standalone_lock_and_receipt(self):
        (self.root / "src-tauri").mkdir()
        (self.root / "src-tauri/Cargo.toml").touch()
        self.sync(True)
        for name in ("Cargo.lock", "SOURCE.sha256", "UPSTREAM"):
            (self.dest / name).write_bytes(b"changed")
            with self.assertRaises(SystemExit):
                checks["verify"](self.dest)
            self.sync(True)


if __name__ == "__main__":
    unittest.main()
