# SPDX-License-Identifier: GPL-2.0-only
"""Provenance, attestation, and live desktop watcher tests for capture_cli (#3978, #3966)."""

import contextlib
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from typing import Iterator

from behavior_capture import CaptureRequest
from capture_cli import (
    AttestedBinaryBindings,
    NativeCargoRun,
    build_capture_output,
    compile_native_runner_binary,
    compiled_test_binary_from_cargo_json,
    load_capture_attestation_inputs,
    verify_capture_attestation_result,
)
from provenance_attestation import sign_attestation
from provenance_host_audit import verify_desktop_binary_image
from test_capture_cli_native import FakeCargoProcess
from test_provenance_attestation import AttestedFixture, NOW, generate_ed25519_keypair


def _write_fake_binary(path: Path, payload: bytes) -> tuple[Path, str]:
    path.write_bytes(payload)
    path.chmod(0o755)
    return path, hashlib.sha256(payload).hexdigest()


class FakeAttestedRunnerProcess:
    """Fake attested runner whose stdout blocks while a grandchild desktop lives and exits."""

    def __init__(self, command: list[str], window_event: threading.Event | None = None, **options: object) -> None:
        self.command = command
        self.pid = 7777
        self._window_event = window_event
        self.stdout: Iterator[str] = self._lines()

    def _lines(self) -> Iterator[str]:
        if self._window_event is not None:
            self._window_event.wait(timeout=2.0)
        yield "attested runner done\n"

    def __enter__(self) -> "FakeAttestedRunnerProcess":
        return self

    def __exit__(self, *args: object) -> None:
        return None

    def wait(self) -> int:
        return 0


class CaptureCliProvenanceTests(unittest.TestCase):
    """Tests for capture_cli host provenance, attestation bindings, and live desktop watching."""

    def setUp(self) -> None:
        self.repo = tempfile.TemporaryDirectory()
        self.addCleanup(self.repo.cleanup)
        root = Path(self.repo.name)
        subprocess.run(["git", "init", "-q", str(root)], check=True)
        (root / "tracked.txt").write_text("committed")
        (root / "Cargo.lock").write_text("version = 3\npackage = []\n")
        (root / "Cargo.toml").write_text('[package]\nname="fixture"\nversion="0.1.0"\n')
        self.git("add", "tracked.txt", "Cargo.lock", "Cargo.toml")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture")
        self.commit = self.git("rev-parse", "HEAD").strip()

    def git(self, *arguments: str) -> str:
        result = subprocess.run(["git", "-C", self.repo.name, *arguments], check=True, capture_output=True, text=True)
        return result.stdout

    def _commit_head_crate(self, lib_rs: str) -> str:
        root = Path(self.repo.name)
        (root / "Cargo.toml").write_text('[package]\nname="oblikovati-head"\nversion="0.1.0"\nedition="2021"\n')
        (root / "Cargo.lock").write_text('version = 3\n\n[[package]]\nname = "oblikovati-head"\nversion = "0.1.0"\n')
        (root / "src").mkdir(exist_ok=True)
        (root / "src/lib.rs").write_text(lib_rs)
        self.git("add", "Cargo.toml", "Cargo.lock", "src/lib.rs")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "head crate")
        return self.git("rev-parse", "HEAD").strip()

    def test_capture_rejects_poisoned_path_shim_and_workspace_cargo_config(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder) / "reports"
            reports.mkdir()
            shim_dir = Path(folder) / "bin"
            shim_dir.mkdir()
            _write_fake_binary(shim_dir / "rustc", b"#!/bin/sh\nexec /usr/bin/rustc \"$@\"\n")
            with self.assertRaisesRegex(ValueError, "script wrapper shim"):
                NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports), "PATH": str(shim_dir)}
                )
        root = Path(self.repo.name)
        (root / ".cargo").mkdir(exist_ok=True)
        (root / ".cargo/config.toml").write_text('[build]\nrustc-wrapper = "sccache"\n')
        self.git("add", ".cargo/config.toml")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "poison config")
        poisoned_commit = self.git("rev-parse", "HEAD").strip()
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            with self.assertRaisesRegex(ValueError, "rustc-wrapper|approved capture setting"):
                NativeCargoRun(root, "application", poisoned_commit, FakeCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports)}
                )

    def test_stream_native_observes_grandchild_desktop_between_stdout_lines(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            runner_bin, runner_sha = _write_fake_binary(tmp / "runner", b"\x7fELFrunner")
            desktop_bin, desktop_sha = _write_fake_binary(tmp / "oblikovati", b"\x7fELFdesktop")
            reports = tmp / "reports"
            reports.mkdir()
            observed = threading.Event()
            polls = 0

            def observe_grandchild(runner_pid: int) -> int | None:
                nonlocal polls
                self.assertEqual(runner_pid, 7777)
                polls += 1
                return 8888 if polls >= 2 else None

            def fake_verify(pid: int, binary: Path, expected_sha: str) -> dict[str, object]:
                if pid == 8888:
                    observed.set()
                return {"pid": pid, "dev": 1, "inode": pid, "sha256": expected_sha, "deleted": False}

            bindings = AttestedBinaryBindings(runner_bin, runner_sha, desktop_bin, desktop_sha)
            runner = NativeCargoRun(
                Path(self.repo.name), "application", self.commit,
                launch=lambda cmd, **kw: FakeAttestedRunnerProcess(cmd, window_event=observed, **kw),
                attested_binaries=bindings, verify_running_image=fake_verify, desktop_pid_observer=observe_grandchild,
            )
            with contextlib.redirect_stdout(io.StringIO()):
                status = runner(reports, {"OBK_BDD_REPORTS": str(reports)})
            self.assertEqual(status, 0)
            self.assertTrue(observed.is_set())
            self.assertEqual(runner.last_desktop_image["pid"], 8888)  # type: ignore[index]
            self.assertEqual(runner.last_desktop_image["sha256"], desktop_sha)  # type: ignore[index]

    def test_stream_native_fails_closed_when_no_live_desktop_pid_observed(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            runner_bin, runner_sha = _write_fake_binary(tmp / "runner", b"\x7fELFrunner")
            desktop_bin, desktop_sha = _write_fake_binary(tmp / "oblikovati", b"\x7fELFdesktop")
            reports = tmp / "reports"
            reports.mkdir()
            bindings = AttestedBinaryBindings(runner_bin, runner_sha, desktop_bin, desktop_sha)

            def fake_verify(pid: int, binary: Path, expected_sha: str) -> dict[str, object]:
                return {"pid": pid, "dev": 1, "inode": pid, "sha256": expected_sha, "deleted": False}

            runner = NativeCargoRun(
                Path(self.repo.name), "application", self.commit,
                launch=lambda cmd, **kw: FakeAttestedRunnerProcess(cmd, **kw),
                attested_binaries=bindings, verify_running_image=fake_verify, desktop_pid_observer=lambda _: None,
            )
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaisesRegex(ValueError, "expected observed live /proc/<pid>/exe verification"):
                    runner(reports, {"OBK_BDD_REPORTS": str(reports)})
            self.assertIsNone(runner.last_desktop_image)
            self.assertFalse((reports / "native-test.log").exists())

    def test_stream_native_fails_closed_when_observed_desktop_verification_fails(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            runner_bin, runner_sha = _write_fake_binary(tmp / "runner", b"\x7fELFrunner")
            desktop_bin, desktop_sha = _write_fake_binary(tmp / "oblikovati", b"\x7fELFdesktop")
            reports = tmp / "reports"
            reports.mkdir()
            bindings = AttestedBinaryBindings(runner_bin, runner_sha, desktop_bin, desktop_sha)

            def fake_verify(pid: int, binary: Path, expected_sha: str) -> dict[str, object]:
                if pid == 9001:
                    raise ValueError("running image pid 9001 SHA-256 mismatch")
                return {"pid": pid, "dev": 1, "inode": pid, "sha256": expected_sha, "deleted": False}

            runner = NativeCargoRun(
                Path(self.repo.name), "application", self.commit,
                launch=lambda cmd, **kw: FakeAttestedRunnerProcess(cmd, **kw),
                attested_binaries=bindings, verify_running_image=fake_verify, desktop_pid_observer=lambda _: 9001,
            )
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaisesRegex(ValueError, "running image pid 9001 SHA-256 mismatch"):
                    runner(reports, {"OBK_BDD_REPORTS": str(reports)})
            self.assertFalse((reports / "native-test.log").exists())

    @unittest.skipUnless(
        sys.platform == "linux" and shutil.which("cargo") and shutil.which("sh"),
        "Linux real compiled test-runner and grandchild desktop /proc/<pid>/exe verification test",
    )
    def test_native_cargo_run_verifies_real_runner_and_grandchild_desktop_without_stdout(self) -> None:
        # Spawn desktop as a GRANDCHILD through /bin/sh with NO stdout while it lives.
        lib_rs = (
            '#[test] fn application_scenarios_use_the_native_window() {\n'
            '    let bin = std::env::var("OBK_BDD_BIN").expect("OBK_BDD_BIN");\n'
            '    let status = std::process::Command::new("sh")\n'
            '        .args(["-c", "\\"$1\\" 0.3", "sh", &bin]).status().expect("spawn grandchild");\n'
            '    assert!(status.success());\n'
            '}\n'
        )
        commit = self._commit_head_crate(lib_rs)
        root = Path(self.repo.name)
        sleep_src = Path(shutil.which("sleep") or "/usr/bin/sleep").resolve()
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            runner_bin = compile_native_runner_binary("application", root, dict(os.environ, CARGO_TARGET_DIR=str(tmp / "target")))
            self.assertTrue(runner_bin.is_file() and runner_bin.name != "cargo")
            runner_sha = hashlib.sha256(runner_bin.read_bytes()).hexdigest()
            desktop_bin = tmp / "oblikovati"
            shutil.copy2(sleep_src, desktop_bin)
            desktop_bin.chmod(0o755)
            desktop_sha = hashlib.sha256(desktop_bin.read_bytes()).hexdigest()

            reports = tmp / "reports"
            reports.mkdir()
            bindings = AttestedBinaryBindings(runner_bin, runner_sha, desktop_bin, desktop_sha)
            runner = NativeCargoRun(root, "application", commit, attested_binaries=bindings)
            with contextlib.redirect_stdout(io.StringIO()):
                status = runner(reports, dict(os.environ, OBK_BDD_REPORTS=str(reports)))
            self.assertEqual(status, 0, (reports / "native-test.log").read_text())
            self.assertEqual(runner.last_running_image["sha256"], runner_sha)  # type: ignore[index]
            self.assertEqual(runner.last_desktop_image["sha256"], desktop_sha)  # type: ignore[index]
            self.assertFalse(runner.last_desktop_image["deleted"])  # type: ignore[index]
            self.assertGreater(runner.last_desktop_image["pid"], 0)  # type: ignore[index]

            for label, bad in (
                ("bad-runner", AttestedBinaryBindings(runner_bin, "0" * 64, desktop_bin, desktop_sha)),
                ("bad-desktop", AttestedBinaryBindings(runner_bin, runner_sha, desktop_bin, "0" * 64)),
            ):
                bad_reports = tmp / label
                bad_reports.mkdir()
                with self.assertRaisesRegex(ValueError, "SHA-256"):
                    NativeCargoRun(root, "application", commit, attested_binaries=bad)(
                        bad_reports, dict(os.environ, OBK_BDD_REPORTS=str(bad_reports))
                    )

    @unittest.skipUnless(sys.platform == "linux", "Linux desktop binary live /proc/<pid>/exe test")
    def test_verify_desktop_binary_image_requires_live_pid_and_verifies_proc_exe(self) -> None:
        sleep_src = Path(shutil.which("sleep") or "/usr/bin/sleep").resolve()
        with tempfile.TemporaryDirectory() as folder:
            desktop_bin = Path(folder) / "oblikovati"
            shutil.copy2(sleep_src, desktop_bin)
            desktop_bin.chmod(0o755)
            desktop_sha = hashlib.sha256(desktop_bin.read_bytes()).hexdigest()
            with self.assertRaisesRegex(ValueError, "expected positive integer PID"):
                verify_desktop_binary_image(desktop_bin, desktop_sha)
            proc = subprocess.Popen([str(desktop_bin), "10"])
            try:
                live = verify_desktop_binary_image(desktop_bin, desktop_sha, desktop_pid=proc.pid)
                self.assertEqual(live["pid"], proc.pid)
                self.assertEqual(live["sha256"], desktop_sha)
                self.assertFalse(live["deleted"])
                with self.assertRaisesRegex(ValueError, "SHA-256"):
                    verify_desktop_binary_image(desktop_bin, "0" * 64, desktop_pid=proc.pid)
            finally:
                proc.terminate()
                proc.wait(timeout=5)

    def test_compiled_test_binary_parser_requires_unique_executable(self) -> None:
        with self.assertRaisesRegex(ValueError, "expected 1 executable"):
            compiled_test_binary_from_cargo_json("", "oblikovati-head", "--lib")
        artifact = json.dumps({
            "reason": "compiler-artifact",
            "package_id": "path+file:///repo#oblikovati-head@0.1.0",
            "profile": {"test": True},
            "target": {"kind": ["lib"], "name": "oblikovati_head"},
            "executable": "/tmp/target/debug/deps/oblikovati_head-abc",
        })
        self.assertEqual(
            compiled_test_binary_from_cargo_json(artifact, "oblikovati-head", "--lib"),
            Path("/tmp/target/debug/deps/oblikovati_head-abc"),
        )

    def test_capture_attestation_inputs_and_verified_output_summary(self) -> None:
        priv, pub = generate_ed25519_keypair()
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            fx = AttestedFixture(root, priv, pub)
            policy_path = root / "policy.json"
            policy_path.write_text(json.dumps(fx.policy_dict()), encoding="utf-8")
            envelope = sign_attestation(fx.payload(), priv, "ci-builder-linux-1")
            att_path = root / "attestation.json"
            att_path.write_text(json.dumps(envelope), encoding="utf-8")
            fake_runner, _ = _write_fake_binary(root / "runner", b"\x7fELF")
            fake_desktop, _ = _write_fake_binary(root / "oblikovati", b"\x7fELFdesktop")

            for args, pattern in (
                ((att_path, None, fake_runner, fake_desktop), "requires both --attestation and --trust-policy"),
                ((None, policy_path, fake_runner, fake_desktop), "requires both --attestation and --trust-policy"),
                ((None, None, fake_runner, None), "--runner-binary and --desktop-binary require both"),
                ((None, None, None, fake_desktop), "--runner-binary and --desktop-binary require both"),
                ((att_path, policy_path, None, None), "requires both --runner-binary and --desktop-binary"),
                ((att_path, policy_path, fake_runner, None), "requires both --runner-binary and --desktop-binary"),
                ((att_path, policy_path, None, fake_desktop), "requires both --runner-binary and --desktop-binary"),
            ):
                with self.assertRaisesRegex(ValueError, pattern):
                    load_capture_attestation_inputs(*args)

            loaded_env, loaded_policy, bindings = load_capture_attestation_inputs(
                att_path, policy_path, fake_runner, fake_desktop
            )
            self.assertEqual(bindings, AttestedBinaryBindings(fake_runner, "e" * 64, fake_desktop, "f" * 64))
            request = CaptureRequest(root, root, root / "out", fx.evidence.row, "source", "app", "Linux", "Vulkan", None)
            summary = verify_capture_attestation_result(root, request, fx.base_receipt_ref, loaded_env, loaded_policy, now_utc=NOW)
            output = build_capture_output(
                fx.base_receipt_ref, summary,
                {"pid": 1234, "sha256": "e" * 64, "deleted": False},
                {"pid": 1235, "sha256": "f" * 64, "deleted": False},
            )
            self.assertFalse(output["historical_only"])
            self.assertEqual(output["attestation"]["key_id"], "ci-builder-linux-1")  # type: ignore[index]
            self.assertEqual(output["running_image"]["sha256"], "e" * 64)  # type: ignore[index]
            self.assertEqual(output["desktop_image"]["sha256"], "f" * 64)  # type: ignore[index]


if __name__ == "__main__":
    unittest.main()
