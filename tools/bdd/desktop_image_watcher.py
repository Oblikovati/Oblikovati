# SPDX-License-Identifier: GPL-2.0-only
"""Background descendant-tree watcher for live desktop running-image verification (#3966)."""

from pathlib import Path
import threading
from typing import Callable


class DesktopImageWatcher:
    """Poll a runner's descendant process tree and verify live desktop /proc/<pid>/exe (#3966); example: with DesktopImageWatcher(...) as watcher: ..."""

    def __init__(
        self,
        runner_pid: int,
        desktop_binary: Path,
        desktop_sha256: str,
        verify_running_image: Callable[[int, Path, str], dict[str, object]],
        observe_pid: Callable[[int], int | None],
        poll_interval_s: float = 0.01,
    ) -> None:
        self._runner_pid = runner_pid
        self._desktop_binary = desktop_binary
        self._desktop_sha256 = desktop_sha256
        self._verify_running_image = verify_running_image
        self._observe_pid = observe_pid
        self._poll_interval_s = poll_interval_s
        self.verified_image: dict[str, object] | None = None
        self.error: Exception | None = None
        self._lock = threading.Lock()
        self._stop = threading.Event()
        self._thread = threading.Thread(target=self._run, name="obk-desktop-watcher", daemon=True)

    def __enter__(self) -> "DesktopImageWatcher":
        """Start background polling while the native runner executes; example: with watcher: ..."""
        self._thread.start()
        return self

    def __exit__(self, *args: object) -> None:
        """Stop background polling and join the watcher thread cleanly; example: with watcher: ..."""
        self._stop.set()
        self._thread.join(timeout=5.0)

    def _run(self) -> None:
        while not self._stop.is_set():
            self.poll_once()
            if self.verified_image is not None or self.error is not None:
                return
            self._stop.wait(self._poll_interval_s)

    def poll_once(self) -> None:
        """Inspect live descendants once under lock and verify any observed desktop PID; example: watcher.poll_once()."""
        with self._lock:
            if self.verified_image is not None or self.error is not None:
                return
            desktop_pid = self._find_pid()
            if desktop_pid is None:
                return
            self._verify_pid(desktop_pid)

    def _find_pid(self) -> int | None:
        try:
            return self._observe_pid(self._runner_pid)
        except ValueError as err:
            self.error = err
            self._stop.set()
            return None

    def _verify_pid(self, desktop_pid: int) -> None:
        try:
            record = self._verify_running_image(
                desktop_pid, self._desktop_binary, self._desktop_sha256
            )
        except ValueError as err:
            self.error = err
            self._stop.set()
            return
        except OSError:
            # Process may exit between discovery and /proc/<pid>/exe read; keep polling.
            return
        self._store_verified_record(record)

    def _store_verified_record(self, record: dict[str, object]) -> None:
        pid = record.get("pid")
        if isinstance(pid, bool) or not isinstance(pid, int) or pid <= 0:
            self.error = ValueError(
                f"native desktop running image pid {pid!r}: expected positive integer PID from /proc/<pid>/exe verification"
            )
            self._stop.set()
            return
        self.verified_image = record
        self._stop.set()

    def finalize(self, status: int) -> dict[str, object] | None:
        """Raise recorded verification errors and fail closed if exit 0 observed no live desktop PID; example: watcher.finalize(0)."""
        if self.error is not None:
            raise self.error
        if status == 0 and self.verified_image is None:
            raise ValueError(
                "native desktop running image: expected observed live /proc/<pid>/exe verification for desktop process, got none"
            )
        return self.verified_image
