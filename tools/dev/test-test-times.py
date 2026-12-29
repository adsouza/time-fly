#!/usr/bin/env python3
"""Tests test-times.py's rules, without building anything."""
import contextlib
import importlib.util
import io
from pathlib import Path
import subprocess
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("test_times", Path(__file__).with_name("test-times.py"))
tt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tt)


class Rules(unittest.TestCase):
    def test_added_tests_leaves_out_helpers_and_moved_tests(self):
        diff = "+    #[test]\n+    fn new() {\n+    fn helper() {\n+#[test]\n+#[should_panic]\n+fn panics() {\n" \
               "-    fn moved() {\n+    #[test]\n+    fn moved() {\n"
        self.assertEqual(tt.added_tests(diff), {"new", "panics"})

    def test_judge(self):
        times = {("a", "m::slow"): 11, ("a", "m::known"): 29, ("a", "m::worse"): 31, ("a", "m::fine"): 9}
        allowed = {("a", "m::known"): 20, ("a", "m::worse"): 20}
        bad, _ = tt.judge(times, allowed, set())
        self.assertEqual([t for _, t, _ in bad], ["m::worse", "m::slow"])

    def test_new_tests_count_together(self):
        times = {("a", f"m::t{i}"): 7 for i in range(3)}
        self.assertEqual(tt.judge(times, {}, {"t0", "t1"})[0], [])
        self.assertIn("take 21.0 s together", tt.judge(times, {}, {"t0", "t1", "t2"})[0][0][2])


class Hook(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.addCleanup(setattr, tt, "ROOT", tt.ROOT)
        tt.ROOT = Path(folder.name)
        tt.git("init", "-q")
        self.commit("start", "one", "two")
        tt.git("update-ref", "refs/remotes/origin/main", "HEAD")

    def commit(self, message, *crates):
        for crate in crates:
            lib = tt.ROOT / "crates" / crate / "src/lib.rs"
            lib.parent.mkdir(parents=True, exist_ok=True)
            with lib.open("a") as f:
                f.write("// line\n")
        tt.git("add", "-A")
        tt.git("-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "--allow-empty", "-m", message)

    def push(self):
        with contextlib.redirect_stderr(io.StringIO()):
            return tt.hook([f"refs/heads/b {tt.git('rev-parse', 'HEAD').strip()} refs/heads/b {'0' * 40}"])

    def test_every_changed_crate_needs_a_record(self):
        self.commit("no crate changed")
        self.assertEqual(self.push(), 0)
        self.commit("change", "one")
        self.assertEqual(self.push(), 1)
        self.commit("timed\n\nTest-times: one (2 new tests, 0.1 s)")
        self.assertEqual(self.push(), 0)
        self.commit("a later push", "one")
        self.assertEqual(self.push(), 0)
        self.commit("another crate", "two")
        self.assertEqual(self.push(), 1)

    def test_deletions_and_tags_pass(self):
        self.commit("change", "one")
        head = tt.git("rev-parse", "HEAD").strip()
        self.assertEqual(tt.hook([f"(delete) {'0' * 40} refs/heads/b {head}", f"refs/tags/v {head} refs/tags/v {'0' * 40}"]), 0)


if __name__ == "__main__":
    unittest.main()
