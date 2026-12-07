"""Exercise the built shell in a Linux pseudo-terminal."""

import fcntl
import os
from pathlib import Path
import pty
import re
import select
import signal
import struct
import subprocess
import termios
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.getenv("HASHVAULT_TUI_BINARY", ROOT / "target/debug/hashvault-tui"))
TEST_GRAPHICS = os.getenv("HASHVAULT_TEST_GRAPHICS", "cell")
CONTROL = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]")


def attach_terminal() -> None:
    """Make the child's redirected stdin its controlling terminal."""
    os.setsid()
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)


class ShellTest(unittest.TestCase):
    """Use real terminal attributes and the terminal's input/output stream."""

    def setUp(self) -> None:
        self.master, self.slave = pty.openpty()
        self.addCleanup(os.close, self.master)
        self.addCleanup(os.close, self.slave)
        self.resize(144, 40)
        self.initial = termios.tcgetattr(self.slave)
        self.child = subprocess.Popen(
            [str(BINARY)],
            stdin=self.slave,
            stdout=self.slave,
            stderr=self.slave,
            env={**os.environ, "TERM": "xterm-kitty", "HASHVAULT_TUI_GRAPHICS": TEST_GRAPHICS},
            preexec_fn=attach_terminal,
        )
        self.addCleanup(self.stop)
        self.pending = bytearray()
        self.output = bytearray()
        # The first read can contain other startup labels that tests still need.
        self.wait_for("Collective hashrate", consume=False)
        self.assertIn(b"\x1b[?1049h", self.output)
        self.assertFalse(termios.tcgetattr(self.slave)[3] & termios.ICANON)

    def stop(self) -> None:
        if self.child.poll() is None:
            self.child.kill()
            self.child.wait(timeout=3)

    def resize(self, columns: int, rows: int) -> None:
        fcntl.ioctl(self.slave, termios.TIOCSWINSZ, struct.pack("HHHH", rows, columns, 0, 0))

    def read_ready(self, timeout: float) -> bool:
        if not select.select([self.master], [], [], timeout)[0]:
            return False
        chunk = os.read(self.master, 65536)
        self.output.extend(chunk)
        self.pending.extend(chunk)
        return bool(chunk)

    def wait_for(self, text: str, *, compact: bool = False, consume: bool = True) -> None:
        expected = text.encode()
        if compact:
            # Ratatui's incremental updates can reuse spaces already on the screen.
            expected = expected.replace(b" ", b"")
        deadline = time.monotonic() + 4
        while time.monotonic() < deadline:
            visible = CONTROL.sub(b"", self.pending)
            if expected in (visible.replace(b" ", b"") if compact else visible):
                if consume:
                    self.pending.clear()
                return
            if not self.read_ready(0.05) and self.child.poll() is not None:
                break
        self.fail(f"{text!r} did not appear in {CONTROL.sub(b'', self.pending).decode(errors='replace')!r}")

    def assert_restored(self, exit_code: int) -> None:
        deadline = time.monotonic() + 4
        while self.child.poll() is None and time.monotonic() < deadline:
            # A child can block writing its last frame or cleanup while the PTY is full.
            self.read_ready(0.05)
        self.assertEqual(self.child.wait(timeout=0), exit_code)
        while self.read_ready(0):
            pass
        self.assertEqual(termios.tcgetattr(self.slave), self.initial)
        self.assertIn(b"\x1b[?1049l", self.output)
        self.assertIn(b"\x1b[?25h", self.output)

    def test_resize_recovers_open_help_and_ctrl_c_restores_terminal(self) -> None:
        os.write(self.master, b"3m?")
        self.wait_for("Keyboard help")
        self.resize(60, 17)
        self.wait_for("Resize terminal")
        self.resize(64, 20)
        self.wait_for("Keyboard help")
        os.write(self.master, b"\x1b")
        self.wait_for("Wallet hashrate history")
        self.assertIn(b"Solo", self.output)
        os.write(self.master, b"\x03")
        self.assert_restored(0)

    def test_capture_and_offline_replay(self) -> None:
        self.wait_for("worker-01")
        os.write(self.master, b"d")
        self.wait_for("Reported offline")
        os.write(self.master, b"q")
        self.assert_restored(0)

    def test_captured_chart_with_units_and_an_inspectable_point(self) -> None:
        self.wait_for("16 kH/s")
        self.assertNotIn(b"\x1b_Ga=T", self.output)
        self.assertNotIn(b"\x1b]66;s=2;10.08", self.output)
        if TEST_GRAPHICS == "auto":
            self.assertIn(b",a=q,", self.output)
        else:
            self.assertNotIn(b"\x1b_G", self.output)
        os.write(self.master, b"\t")
        self.wait_for("Sample")
        os.write(self.master, b"q")
        self.assert_restored(0)

    def test_workers_filter_applies_cancels_and_clears_from_the_keyboard(self) -> None:
        os.write(self.master, b"2/")
        self.wait_for("Enter Apply")
        os.write(self.master, b"WORKER-02\r")
        self.wait_for("1 match", compact=True)
        os.write(self.master, b"/\x15q3?")
        self.wait_for("q3?")
        os.write(self.master, b"\x1b")
        self.wait_for("WORKER-02")
        os.write(self.master, b"/\x15missing\r")
        self.wait_for("No reported workers match")
        os.write(self.master, b"/\x15\r")
        self.wait_for("worker-01")
        os.write(self.master, b"q")
        self.assert_restored(0)

    def test_compact_archive_filter_recovers_draft_and_opens_omitted_worker(self) -> None:
        os.write(self.master, b"ddd")
        self.wait_for("Worker omitted")
        self.resize(64, 20)
        self.wait_for("Enter Inspect")
        os.write(self.master, b"3v")
        self.wait_for("No longer reported")
        os.write(self.master, b"/01")
        self.wait_for("Enter Apply")
        self.resize(60, 17)
        self.wait_for("Resize terminal")
        self.resize(64, 20)
        self.wait_for("Archive picker")
        os.write(self.master, b"\r")
        self.wait_for("1 match", compact=True)
        os.write(self.master, b"\r")
        self.wait_for("5.95 kH/s")
        os.write(self.master, b"\t")
        self.wait_for("No longer reported")
        os.write(self.master, b"\x1b")
        self.wait_for("Picker")
        os.write(self.master, b"q")
        self.assert_restored(0)

    def test_quit_at_below_minimum_restores_terminal(self) -> None:
        self.resize(60, 17)
        self.wait_for("Resize terminal")
        os.write(self.master, b"q")
        self.assert_restored(0)

    def test_sigterm_restores_terminal(self) -> None:
        self.child.send_signal(signal.SIGTERM)
        self.assert_restored(143)


class StartupTest(unittest.TestCase):
    """Check rejected startup before terminal mutations."""

    def test_noninteractive_start_is_an_error_without_screen_escapes(self) -> None:
        result = subprocess.run(
            [str(BINARY)], capture_output=True, stdin=subprocess.DEVNULL, check=False, timeout=4
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"interactive terminal", result.stderr)
        self.assertNotIn(b"\x1b", result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
