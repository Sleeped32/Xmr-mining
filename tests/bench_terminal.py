"""Measure application-side rendering in a drained Linux PTY with fixed cell geometry."""

import argparse
from collections.abc import Callable, Iterator
from contextlib import contextmanager
import errno
import fcntl
from functools import partial
import json
import os
from pathlib import Path
import pty
import re
import select
import statistics
import struct
import subprocess
import termios
import time

from pty_shell import attach_terminal


IMAGE = re.compile(rb"\x1b_Ga=T,[^;]*?\bz=([12])[,;]")
SIZES = ((104, 28), (80, 24), (64, 20), (60, 17), (136, 36))
Metrics = dict[str, int | float]


class Terminal:
    """Drive one release process and read its output concurrently with each action."""

    def __init__(self, master: int, slave: int, child: subprocess.Popen[bytes]) -> None:
        self.master = master
        self.slave = slave
        self.child = child

    def send(self, value: bytes) -> None:
        os.write(self.master, value)

    def resize(self, columns: int, rows: int) -> None:
        size = struct.pack("HHHH", rows, columns, columns * 8, rows * 18)
        fcntl.ioctl(self.slave, termios.TIOCSWINSZ, size)

    def receive(self, seconds: float) -> tuple[bytes, float]:
        start = last = time.monotonic()
        output = bytearray()
        # Observe the full interval. Extend it if a burst is still arriving near its end.
        until = start + seconds
        deadline = until + 0.5
        while time.monotonic() < until:
            if not select.select([self.master], [], [], max(0, until - time.monotonic()))[0]:
                break
            try:
                chunk = os.read(self.master, 65536)
            except OSError as error:
                if error.errno == errno.EIO:
                    break
                raise
            output.extend(chunk)
            last = time.monotonic()
            until = min(deadline, max(until, last + 0.006))
        return bytes(output), (last - start) * 1_000

    def resources(self) -> tuple[int, int, int]:
        proc = Path("/proc") / str(self.child.pid)
        fields = (proc / "stat").read_text().rsplit(") ", 1)[1].split()
        status = (proc / "status").read_text()
        memory = dict(re.findall(r"^(VmRSS|VmHWM):\s+(\d+)", status, re.MULTILINE))
        return int(fields[11]) + int(fields[12]), int(memory["VmRSS"]), int(memory["VmHWM"])


@contextmanager
def session(binary: Path, native: bool) -> Iterator[Terminal]:
    """Open a fixture terminal and answer the Kitty probe only in the native case."""
    master, slave = pty.openpty()
    child = None
    try:
        modes = termios.tcgetattr(slave)
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 36, 136, 1088, 648))
        environment = os.environ.copy()
        environment.pop("NO_COLOR", None)
        environment.update(TERM="xterm-kitty", HASHVAULT_TUI_GRAPHICS="auto" if native else "cell")
        child = subprocess.Popen(
            [binary], stdin=slave, stdout=slave, stderr=slave, env=environment,
            preexec_fn=attach_terminal,
        )
        terminal = Terminal(master, slave, child)
        if native:
            probe, _ = terminal.receive(0.04)
            match = re.search(rb"\x1b_Gi=(\d+),", probe)
            if match is None:
                raise RuntimeError("Kitty probe missing")
            terminal.send(
                b"\x1b[1;1R\x1b[1;3R\x1b[1;5R\x1b_Gi=" + match[1]
                + b";OK\x1b\\\x1b[6;18;8t\x1b[?61;22c"
            )
        first, _ = terminal.receive(0.12)
        if b"Collective hashrate" not in first or bool(IMAGE.search(first)) != native:
            raise RuntimeError("Initial display does not match requested renderer")
        yield terminal
        terminal.send(b"q")
        restore, _ = terminal.receive(0.1)
        if child.wait(timeout=2) != 0 or b"\x1b[?1049l" not in restore or termios.tcgetattr(slave) != modes:
            raise RuntimeError("Terminal state was not restored")
    finally:
        if child is not None and child.poll() is None:
            child.kill()
            child.wait(timeout=2)
        os.close(master)
        os.close(slave)


def measure(terminal: Terminal, actions: list[Callable[[], None]], window: float) -> Metrics:
    """Report counts, CPU time and elapsed time to the last PTY output read."""
    ticks, before, _ = terminal.resources()
    results = []
    for action in actions:
        action()
        results.append(terminal.receive(window))
    elapsed_ticks, after, high_water = terminal.resources()
    native_transfers = [z for output, _ in results for z in IMAGE.findall(output)]
    durations = [latency for output, latency in results if output]
    p95 = max(durations, default=0)
    if len(durations) > 1:
        p95 = statistics.quantiles(durations, n=20, method="inclusive")[-1]
    return {
        "actions": len(actions), "output_frames": len(durations),
        "bytes": sum(len(output) for output, _ in results),
        "base_uploads": native_transfers.count(b"1"), "cursor_uploads": native_transfers.count(b"2"),
        "cpu_ms": (elapsed_ticks - ticks) * 1000 / os.sysconf("SC_CLK_TCK"),
        "rss_start_kib": before, "rss_end_kib": after, "rss_peak_kib": high_water,
        "output_median_ms": round(statistics.median(durations), 3) if durations else 0,
        "output_p95_ms": round(p95, 3),
    }


def run(
    binary: Path, native: bool, repetitions: int, idle: float, check_cache: bool,
) -> list[dict[str, int | Metrics]]:
    """Repeat the same navigation, replay and resize workload in fresh processes."""
    results = []
    for repetition in range(repetitions):
        with session(binary, native) as terminal:
            def keys(values: list[bytes]) -> Metrics:
                return measure(terminal, [partial(terminal.send, value) for value in values], 0.04)

            idle_stats = measure(terminal, [lambda: None], idle)
            keys([b"\t"])
            cursor = keys([b"\x1b[D"] * 32)
            if cursor["output_frames"] != cursor["actions"]:
                raise RuntimeError("Cursor workload missed at least one update")
            if check_cache and (cursor["base_uploads"] != 0 or cursor["cursor_uploads"] == 0):
                raise RuntimeError(f"Cursor should change its own image only, observed {cursor}")
            ranges = keys([b"]", b"]", b"[", b"["] * 4)
            keys([b"\t"])
            replay = keys([b"d"] * 16)
            keys([b"ddd", b"3v", b"\r"])
            sparse = keys([b"\x1b[D", b"\x1b[C", b"?", b"\x1b"] * 4)
            keys([b"1\t"])
            resize = measure(
                terminal, [partial(terminal.resize, *size) for size in SIZES * 4], 0.04
            )
            results.append({
                "repetition": repetition + 1, "idle": idle_stats, "cursor": cursor,
                "ranges": ranges, "replay": replay, "sparse": sparse, "resize": resize,
            })
    return results


def main() -> None:
    """Write per-repetition JSON for comparison or archival."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--mode", choices=("native", "cell"), default="native")
    parser.add_argument("--repetitions", type=int, default=3)
    parser.add_argument("--idle", type=float, default=5)
    parser.add_argument("--check-cursor-cache", action="store_true")
    args = parser.parse_args()
    if args.check_cursor_cache and args.mode != "native":
        parser.error("--check-cursor-cache requires --mode native")
    results = run(
        args.binary.resolve(), args.mode == "native", args.repetitions, args.idle, args.check_cursor_cache,
    )
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
