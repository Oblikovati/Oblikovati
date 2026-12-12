# SPDX-License-Identifier: GPL-2.0-only
"""Exercise the native runner's report ownership boundary."""

import contextlib
import hashlib
import io
import json
import subprocess
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

from behavior_capture import CaptureRequest
from capture_cli import (
    NativeCargoRun,
    build_capture_output,
    load_capture_attestation_inputs,
    verify_capture_attestation_result,
)
from provenance_attestation import sign_attestation
from test_provenance_attestation import AttestedFixture, NOW, generate_ed25519_keypair


class FakeCargoProcess:
    """A native runner that refuses a report directory containing prior artifacts."""

    def __init__(self, command: list[str], **options: object) -> None:
        environment = options["env"]
        assert isinstance(environment, dict)
        self.reports = Path(environment["OBK_BDD_REPORTS"])
        source = Path(str(options["cwd"]))
        self.source = source
        assert (source / "tracked.txt").read_text() == "committed"
        assert not (source / "ignored.txt").exists()
        target = Path(environment["CARGO_TARGET_DIR"])
        assert target.is_absolute() and not target.exists()
        assert target != source and not target.is_relative_to(source)
        if list(self.reports.iterdir()):
            raise ValueError(f"reports {self.reports}: expected an empty directory")
        self.stdout = iter(["native output\n"])

    def __enter__(self) -> "FakeCargoProcess":
        return self

    def __exit__(self, *args: object) -> None:
        return None

    def wait(self) -> int:
        return 0


class FakeFailingCargoProcess(FakeCargoProcess):
    def wait(self) -> int:
        return 7


class FakeConcurrentLogProcess(FakeCargoProcess):
    def wait(self) -> int:
        (self.reports / "native-test.log").write_text("concurrent evidence\n")
        return 0


class FakeInjectedConfigProcess(FakeCargoProcess):
    def wait(self) -> int:
        config = self.source.parent / ".cargo"
        config.mkdir()
        (config / "config.toml").write_text("[build]\n")
        return 0


class FakeChangedManifestProcess(FakeCargoProcess):
    def wait(self) -> int:
        (self.source / "Cargo.toml").write_text('[package]\nname="changed"\nversion="0.1.0"\n')
        return 0


class NativeCargoRunTests(unittest.TestCase):
    def setUp(self) -> None:
        self.repo = tempfile.TemporaryDirectory()
        self.addCleanup(self.repo.cleanup)
        root = Path(self.repo.name)
        subprocess.run(["git", "init", "-q", str(root)], check=True)
        (root / "tracked.txt").write_text("committed")
        (root / "Cargo.lock").write_text("version = 3\npackage = []\n")
        (root / "Cargo.toml").write_text('[package]\nname="fixture"\nversion="0.1.0"\n')
        (root / ".gitignore").write_text("ignored.txt\n")
        self.git("add", "tracked.txt", ".gitignore", "Cargo.lock", "Cargo.toml")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture")
        self.commit = self.git("rev-parse", "HEAD").strip()
        (root / "ignored.txt").write_text("untracked build input")
        (root / "tracked.txt").write_text("uncommitted change")

    def git(self, *arguments: str) -> str:
        result = subprocess.run(["git", "-C", self.repo.name, *arguments], check=True, capture_output=True, text=True)
        return result.stdout

    def test_child_sees_empty_reports_and_log_is_retained(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            with contextlib.redirect_stdout(io.StringIO()):
                status = NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports)}
                )
            self.assertEqual(status, 0)
            self.assertEqual((reports / "native-test.log").read_text(), "native output\n")

    def ignored_include_commit(self) -> str:
        root = Path(self.repo.name)
        (root / "Cargo.toml").write_text(
            '[package]\nname="oblikovati-head"\nversion="0.1.0"\nedition="2021"\n'
        )
        (root / "Cargo.lock").write_text(
            'version = 3\n\n[[package]]\nname = "oblikovati-head"\nversion = "0.1.0"\n'
        )
        (root / "src").mkdir()
        (root / "src/lib.rs").write_text('const INPUT: &str = include_str!("../ignored.txt");\n')
        self.git("add", "Cargo.toml", "Cargo.lock", "src/lib.rs")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture crate")
        return self.git("rev-parse", "HEAD").strip()

    @unittest.skipUnless(shutil.which("cargo"), "requires Cargo")
    def test_real_cargo_cannot_read_ignored_checkout_input(self) -> None:
        root = Path(self.repo.name)
        commit = self.ignored_include_commit()
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
            reports = Path(folder)
            env = dict(os.environ, CARGO_TARGET_DIR=str(root / "user-target"))
            status = NativeCargoRun(root, "application", commit)(reports, env)
            self.assertNotEqual(status, 0)
            self.assertIn("ignored.txt", (reports / "native-test.log").read_text())
            self.assertFalse((root / "user-target").exists())

    @unittest.skipUnless(shutil.which("cargo"), "requires Cargo")
    def test_real_cargo_runs_with_exported_runtime_asset(self) -> None:
        root = Path(self.repo.name)
        self.ignored_include_commit()
        (root / "src/lib.rs").write_text(
            '#[test] fn application_scenarios_use_the_native_window() { '
            'let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")); '
            'assert_eq!(std::fs::read_to_string(dir.join("tracked.txt")).unwrap(), "committed"); '
            'assert!(std::env::current_exe().unwrap().is_file()); }\n'
        )
        self.git("add", "src/lib.rs")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "runtime asset")
        commit = self.git("rev-parse", "HEAD").strip()
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
            reports = Path(folder)
            status = NativeCargoRun(root, "application", commit)(reports, dict(os.environ))
            self.assertEqual(status, 0, (reports / "native-test.log").read_text())
            self.assertIn("1 passed", (reports / "native-test.log").read_text())

    @unittest.skipUnless(shutil.which("cargo"), "requires Cargo")
    def test_real_cargo_ignores_caller_flags_and_home_config(self) -> None:
        root = Path(self.repo.name)
        self.ignored_include_commit()
        (root / "src/lib.rs").write_text(
            '#[test] fn application_scenarios_use_the_native_window() { '
            'assert!(!cfg!(probe_override)); }\n'
        )
        self.git("add", "src/lib.rs")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "flags")
        commit = self.git("rev-parse", "HEAD").strip()
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
            reports = Path(folder) / "reports"
            reports.mkdir()
            home = Path(folder) / "caller-cargo"
            home.mkdir()
            (home / "config.toml").write_text('[build]\nrustc-wrapper = "/does-not-exist"\n')
            env = dict(os.environ, CARGO_HOME=str(home), RUSTFLAGS="--cfg probe_override", RUSTC_WRAPPER="/does-not-exist")
            status = NativeCargoRun(root, "application", commit)(reports, env)
            self.assertEqual(status, 0, (reports / "native-test.log").read_text())

    def test_capture_rejects_forged_registry_archive_before_launch(self) -> None:
        root = Path(self.repo.name)
        (root / "Cargo.lock").write_text(
            'version=3\n[[package]]\nname="example"\nversion="1.0.0"\n'
            'source="registry+https://github.com/rust-lang/crates.io-index"\n'
            'checksum="' + "0" * 64 + '"\n'
        )
        self.git("add", "Cargo.lock")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "registry fixture")
        commit = self.git("rev-parse", "HEAD").strip()
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder) / "reports"
            reports.mkdir()
            cache = Path(folder) / "home/registry/cache/index"
            cache.mkdir(parents=True)
            (cache / "example-1.0.0.crate").write_bytes(b"forged")
            env = {"CARGO_HOME": str(Path(folder) / "home"), "OBK_BDD_REPORTS": str(reports)}
            with self.assertRaisesRegex(ValueError, "expected locked SHA-256"):
                NativeCargoRun(root, "application", commit, FakeCargoProcess)(reports, env)
            self.assertFalse((reports / "native-test.log").exists())

    def git_config_fixture_commit(self) -> str:
        root = Path(self.repo.name)
        self.ignored_include_commit()
        (root / "src/lib.rs").write_text('#[test] fn application_scenarios_use_the_native_window() {}\n')
        (root / "build.rs").write_text(
            'fn main() { let output = std::process::Command::new("git").args(["config", "--global", "--get", "probe.value"]).output().unwrap(); assert!(!output.status.success()); }\n'
        )
        self.git("add", "src/lib.rs", "build.rs")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "Git config fixture")
        return self.git("rev-parse", "HEAD").strip()

    @unittest.skipUnless(shutil.which("cargo") and shutil.which("git"), "requires Cargo and Git")
    def test_real_capture_build_cannot_read_caller_global_git_config(self) -> None:
        root = Path(self.repo.name)
        commit = self.git_config_fixture_commit()
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            folder = Path(directory)
            reports, home = folder / "reports", folder / "home"
            reports.mkdir()
            home.mkdir()
            (home / ".gitconfig").write_text('[probe]\n value = injected\n')
            env = dict(os.environ, HOME=str(home), RUSTUP_HOME=os.environ.get("RUSTUP_HOME", str(Path.home() / ".rustup")))
            status = NativeCargoRun(root, "application", commit)(reports, env)
            self.assertEqual(status, 0, (reports / "native-test.log").read_text())

    def test_capture_refuses_committed_compiler_redirect_before_launch(self) -> None:
        root = Path(self.repo.name)
        (root / ".cargo").mkdir()
        (root / ".cargo/config.toml").write_text('[build]\nrustc-wrapper="/bad"\n')
        self.git("add", ".cargo/config.toml")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "bad config")
        commit = self.git("rev-parse", "HEAD").strip()
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            with self.assertRaisesRegex(ValueError, "expected an approved capture setting"):
                NativeCargoRun(root, "application", commit, FakeCargoProcess)(reports, {"OBK_BDD_REPORTS": str(reports)})
            self.assertFalse((reports / "native-test.log").exists())

    @unittest.skipUnless(shutil.which("cargo"), "requires Cargo")
    def test_real_capture_refuses_build_script_lockfile_change(self) -> None:
        root = Path(self.repo.name)
        self.ignored_include_commit()
        (root / "src/lib.rs").write_text('#[test] fn application_scenarios_use_the_native_window() {}\n')
        (root / "build.rs").write_text(
            'fn main() { std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.lock"), "changed").unwrap(); }\n'
        )
        self.git("add", "src/lib.rs", "build.rs")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "lock fixture")
        commit = self.git("rev-parse", "HEAD").strip()
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
            reports = Path(folder)
            with self.assertRaisesRegex(ValueError, "expected unchanged capture lockfile"):
                NativeCargoRun(root, "application", commit)(reports, dict(os.environ))
            self.assertFalse((reports / "native-test.log").exists())

    def test_failed_child_output_is_still_recorded(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            with contextlib.redirect_stdout(io.StringIO()):
                status = NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeFailingCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports)}
                )
            self.assertEqual(status, 7)
            self.assertEqual((reports / "native-test.log").read_text(), "native output\n")

    def test_concurrent_log_is_not_overwritten(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(FileExistsError):
                    NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeConcurrentLogProcess)(
                        reports, {"OBK_BDD_REPORTS": str(reports)}
                    )
            self.assertEqual((reports / "native-test.log").read_text(), "concurrent evidence\n")

    def test_other_existing_artifacts_are_left_untouched(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            existing = reports / "existing.json"
            existing.write_text("prior evidence\n")
            with self.assertRaisesRegex(ValueError, "expected an empty directory"):
                NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports)}
                )
            self.assertEqual(existing.read_text(), "prior evidence\n")
            self.assertFalse((reports / "native-test.log").exists())

    def test_new_ancestor_config_prevents_publication(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            runner = NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeInjectedConfigProcess)
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaisesRegex(ValueError, "ancestor configuration"):
                    runner(reports, {"OBK_BDD_REPORTS": str(reports)})
            self.assertFalse((reports / "native-test.log").exists())

    def test_changed_manifest_prevents_publication(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            runner = NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeChangedManifestProcess)
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaisesRegex(ValueError, "expected unchanged capture manifests"):
                    runner(reports, {"OBK_BDD_REPORTS": str(reports)})
            self.assertFalse((reports / "native-test.log").exists())

    def test_existing_log_is_not_overwritten(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            log = reports / "native-test.log"
            log.write_text("prior evidence\n")
            with self.assertRaises((OSError, ValueError)):
                NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports)}
                )
            self.assertEqual(log.read_text(), "prior evidence\n")

    def test_capture_rejects_poisoned_path_shim_and_workspace_cargo_config(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder) / "reports"
            reports.mkdir()
            shim_dir = Path(folder) / "bin"
            shim_dir.mkdir()
            shim = shim_dir / "rustc"
            shim.write_bytes(b"#!/bin/sh\nexec /usr/bin/rustc \"$@\"\n")
            shim.chmod(0o755)
            with self.assertRaisesRegex(ValueError, "script wrapper shim"):
                NativeCargoRun(Path(self.repo.name), "application", self.commit, FakeCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports), "PATH": str(shim_dir)}
                )

        root = Path(self.repo.name)
        (root / ".cargo").mkdir(exist_ok=True)
        (root / ".cargo" / "config.toml").write_text('[build]\nrustc-wrapper = "sccache"\n')
        self.git("add", ".cargo/config.toml")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "poison config")
        poisoned_commit = self.git("rev-parse", "HEAD").strip()
        with tempfile.TemporaryDirectory() as folder:
            reports = Path(folder)
            with self.assertRaisesRegex(ValueError, "rustc-wrapper|approved capture setting"):
                NativeCargoRun(root, "application", poisoned_commit, FakeCargoProcess)(
                    reports, {"OBK_BDD_REPORTS": str(reports)}
                )

    @unittest.skipUnless(sys.platform == "linux", "Linux /proc/<pid>/exe capture verification test")
    def test_native_cargo_run_verifies_live_child_running_image_identity(self) -> None:
        sleep_src = Path(shutil.which("sleep") or "/usr/bin/sleep").resolve()
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            reports = tmp / "reports"
            reports.mkdir()
            runner_bin = tmp / "attested-runner"
            shutil.copy2(sleep_src, runner_bin)
            runner_bin.chmod(0o755)
            expected_sha = hashlib.sha256(runner_bin.read_bytes()).hexdigest()

            def launch_live(_command: list[str], **_options: object) -> subprocess.Popen[str]:
                return subprocess.Popen(
                    [str(runner_bin), "0.5"],
                    stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT,
                    text=True,
                )

            runner = NativeCargoRun(
                Path(self.repo.name),
                "application",
                self.commit,
                launch=launch_live,
                expected_running_binary=(runner_bin, expected_sha),
            )
            with contextlib.redirect_stdout(io.StringIO()):
                status = runner(reports, {"OBK_BDD_REPORTS": str(reports)})
            self.assertEqual(status, 0)
            self.assertIsNotNone(runner.last_running_image)
            assert runner.last_running_image is not None
            self.assertEqual(runner.last_running_image["sha256"], expected_sha)
            self.assertFalse(runner.last_running_image["deleted"])

            bad_reports = tmp / "bad-reports"
            bad_reports.mkdir()
            bad_runner = NativeCargoRun(
                Path(self.repo.name),
                "application",
                self.commit,
                launch=launch_live,
                expected_running_binary=(runner_bin, "0" * 64),
            )
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                bad_runner(bad_reports, {"OBK_BDD_REPORTS": str(bad_reports)})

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
            fake_bin = root / "runner"
            fake_bin.write_bytes(b"\x7fELF")

            with self.assertRaisesRegex(ValueError, "requires both"):
                load_capture_attestation_inputs(att_path, None, None)
            with self.assertRaisesRegex(ValueError, "requires both"):
                load_capture_attestation_inputs(None, policy_path, None)
            with self.assertRaisesRegex(ValueError, "--runner-binary requires both"):
                load_capture_attestation_inputs(None, None, fake_bin)

            loaded_env, loaded_policy, binding = load_capture_attestation_inputs(
                att_path, policy_path, fake_bin
            )
            self.assertEqual(binding, (fake_bin, "e" * 64))

            request = CaptureRequest(
                root,
                root,
                root / "out",
                fx.evidence.row,
                "source",
                "app",
                "Linux",
                "Vulkan",
                None,
            )
            summary = verify_capture_attestation_result(
                root, request, fx.base_receipt_ref, loaded_env, loaded_policy, now_utc=NOW
            )
            output = build_capture_output(
                fx.base_receipt_ref,
                summary,
                {"pid": 1234, "sha256": "e" * 64, "deleted": False},
            )
            self.assertFalse(output["historical_only"])
            self.assertEqual(output["attestation"]["key_id"], "ci-builder-linux-1")
            self.assertEqual(output["attestation"]["runner_sha256"], "e" * 64)
            self.assertEqual(output["running_image"]["sha256"], "e" * 64)


if __name__ == "__main__":
    unittest.main()
