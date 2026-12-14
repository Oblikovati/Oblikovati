# SPDX-License-Identifier: GPL-2.0-only
"""Unit and live replacement-race tests for build provenance audits (#3978, #3966)."""

from pathlib import Path
import hashlib
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest

from behavior_evidence import verify_receipt
from provenance_host_audit import (
    audit_cargo_configs,
    audit_path_toolchain,
    descendant_process_ids,
    find_live_desktop_child_pid,
    inspect_running_image,
    record_clean_binary_provenance,
    verify_desktop_binary_image,
    verify_running_image_identity,
)
from test_provenance_attestation import AttestedFixture, NOW, generate_ed25519_keypair


def _make_executable(path: Path, content: bytes) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(content)
    path.chmod(0o755)
    return path


def _fake_elf(label: bytes) -> bytes:
    return b"\x7fELF\x02\x01\x01\x00" + label


class CargoConfigAuditTests(unittest.TestCase):
    """Tests inspecting workspace, ancestor, and $CARGO_HOME Cargo configs (#3978)."""

    def test_clean_workspace_and_cargo_home_pass_and_record_digests(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            ws = root / "org" / "repo"
            cargo_home = root / "cargo-home"
            (ws / ".cargo").mkdir(parents=True)
            cargo_home.mkdir()
            cfg = ws / ".cargo" / "config.toml"
            cfg.write_text('[alias]\nxtask = "run --package oblikovati-build --"\n', encoding="utf-8")
            (cargo_home / "config.toml").write_text("[net]\noffline = true\n", encoding="utf-8")

            audited = audit_cargo_configs(ws, env={"CARGO_HOME": str(cargo_home)})
            scopes = {entry["scope"] for entry in audited}
            self.assertEqual(scopes, {"workspace", "cargo_home"})
            self.assertEqual(len(audited), 2)
            self.assertEqual(audited[0]["sha256"], hashlib.sha256(cfg.read_bytes()).hexdigest())

    def test_workspace_build_and_env_overrides_are_rejected(self) -> None:
        cases = [
            ('[build]\nrustc-wrapper = "sccache"\n', "rustc-wrapper"),
            ('[build]\nrustc-workspace-wrapper = "clippy-shim"\n', "rustc-workspace-wrapper"),
            ('[build]\nlinker = "/tmp/fake-ld"\n', "linker"),
            ('[build]\nrunner = "/tmp/fake-runner"\n', "runner"),
            ('[target.x86_64-unknown-linux-gnu]\nlinker = "/tmp/ld"\n', "linker"),
            ('[target.x86_64-unknown-linux-gnu]\nrunner = "/tmp/run"\n', "runner"),
            ('[env]\nRUSTFLAGS = "-C opt-level=0"\n', r"\[env\]"),
        ]
        for content, pattern in cases:
            with tempfile.TemporaryDirectory() as folder:
                ws = Path(folder) / "repo"
                (ws / ".cargo").mkdir(parents=True)
                (ws / ".cargo" / "config.toml").write_text(content, encoding="utf-8")
                with self.assertRaisesRegex(ValueError, pattern):
                    audit_cargo_configs(ws, env={})

    def test_ancestor_and_cargo_home_config_overrides_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            ws = root / "a" / "b" / "repo"
            ws.mkdir(parents=True)
            ancestor_cfg = root / "a" / ".cargo" / "config"
            ancestor_cfg.parent.mkdir(parents=True)
            ancestor_cfg.write_text('[build]\nrustc-wrapper = "/tmp/wrap"\n', encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "rustc-wrapper"):
                audit_cargo_configs(ws, env={})
            ancestor_cfg.unlink()

            cargo_home = root / "cargo-home"
            cargo_home.mkdir()
            (cargo_home / "config.toml").write_text('[env]\nCC = "/tmp/cc"\n', encoding="utf-8")
            with self.assertRaisesRegex(ValueError, r"\[env\]"):
                audit_cargo_configs(ws, env={"CARGO_HOME": str(cargo_home)})

    def test_symlink_cargo_config_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            ws = root / "repo"
            (ws / ".cargo").mkdir(parents=True)
            target = root / "outside.toml"
            target.write_text("[net]\noffline = true\n", encoding="utf-8")
            (ws / ".cargo" / "config.toml").symlink_to(target)
            with self.assertRaisesRegex(ValueError, "non-symlink"):
                audit_cargo_configs(ws, env={})


class PathToolchainAuditTests(unittest.TestCase):
    """Tests scanning PATH for compiler/linker wrapper shims (#3978)."""

    def test_clean_elf_toolchain_records_canonical_realpaths_and_digests(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            bin_dir = Path(folder) / "bin"
            rustc = _make_executable(bin_dir / "rustc", _fake_elf(b"rustc-1.85"))
            cargo = _make_executable(bin_dir / "cargo", _fake_elf(b"cargo-1.85"))
            ld = _make_executable(bin_dir / "ld", _fake_elf(b"ld-bfd"))

            result = audit_path_toolchain(str(bin_dir), allowed_prefixes=(bin_dir,))
            self.assertEqual(set(result), {"rustc", "cargo", "ld"})
            self.assertEqual(result["rustc"]["realpath"], str(rustc.resolve()))
            self.assertEqual(result["cargo"]["sha256"], hashlib.sha256(cargo.read_bytes()).hexdigest())
            self.assertEqual(result["ld"]["sha256"], hashlib.sha256(ld.read_bytes()).hexdigest())

    def test_shebang_script_shim_on_path_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            bin_dir = Path(folder) / "bin"
            _make_executable(bin_dir / "rustc", b"#!/bin/sh\nexec /usr/bin/rustc \"$@\"\n")
            with self.assertRaisesRegex(ValueError, "script wrapper shim"):
                audit_path_toolchain(str(bin_dir))

    def test_sccache_distcc_and_symlink_to_wrapper_are_rejected(self) -> None:
        for wrapper in ("sccache", "distcc"):
            with tempfile.TemporaryDirectory() as folder:
                bin_dir = Path(folder) / "bin"
                _make_executable(bin_dir / wrapper, _fake_elf(wrapper.encode()))
                with self.assertRaisesRegex(ValueError, "forbidden compiler cache"):
                    audit_path_toolchain(str(bin_dir))

        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            shim_dir = root / "shim"
            cache_dir = root / "cache"
            target = _make_executable(cache_dir / "sccache", _fake_elf(b"sccache"))
            shim_dir.mkdir()
            (shim_dir / "cc").symlink_to(target)
            with self.assertRaisesRegex(ValueError, "symlink resolves to wrapper"):
                audit_path_toolchain(str(shim_dir))

    def test_relative_path_entry_and_unapproved_prefix_are_rejected(self) -> None:
        with self.assertRaisesRegex(ValueError, "absolute directories"):
            audit_path_toolchain(".:/usr/bin")
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            approved = root / "approved"
            rogue = root / "rogue"
            approved.mkdir()
            _make_executable(rogue / "clang", _fake_elf(b"rogue-clang"))
            with self.assertRaisesRegex(ValueError, "outside allowed prefixes"):
                audit_path_toolchain(f"{rogue}:{approved}", allowed_prefixes=(approved,))


class RunningImageAndReplacementRaceTests(unittest.TestCase):
    """Tests clean-env binary provenance and live /proc/<pid>/exe replacement-race rejection (#3966, #3978)."""

    def test_clean_binary_provenance_records_digest_and_rejects_dirty_env(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            ws = root / "repo"
            bin_dir = root / "toolchain"
            cargo_home = root / "cargo-home"
            ws.mkdir()
            cargo_home.mkdir()
            _make_executable(bin_dir / "rustc", _fake_elf(b"rustc"))
            app_bin = _make_executable(root / "oblikovati", _fake_elf(b"oblikovati-binary"))
            env = {"PATH": str(bin_dir), "CARGO_HOME": str(cargo_home), "LC_ALL": "C"}

            prov = record_clean_binary_provenance(
                app_bin, ws, env, allowed_tool_prefixes=(bin_dir,)
            )
            self.assertTrue(prov["clean_env_verified"])
            self.assertEqual(prov["binary_sha256"], hashlib.sha256(app_bin.read_bytes()).hexdigest())
            self.assertIn("rustc", prov["toolchain"])

            dirty = dict(env, CC="/tmp/fake-cc")
            with self.assertRaisesRegex(ValueError, "forbidden compiler"):
                record_clean_binary_provenance(app_bin, ws, dirty)

    @unittest.skipUnless(sys.platform == "linux", "Linux /proc/<pid>/exe replacement-race test")
    def test_live_running_image_identity_and_post_launch_replacement_race_are_detected(self) -> None:
        sleep_src = Path(shutil.which("sleep") or "/usr/bin/sleep").resolve()
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            launched = tmp / "runner-bin"
            shutil.copy2(sleep_src, launched)
            launched.chmod(0o755)
            expected_sha = hashlib.sha256(launched.read_bytes()).hexdigest()

            proc = subprocess.Popen([str(launched), "30"])
            try:
                verified = verify_running_image_identity(proc.pid, launched, expected_sha)
                st = os.stat(launched)
                self.assertEqual(verified["dev"], st.st_dev)
                self.assertEqual(verified["inode"], st.st_ino)
                self.assertEqual(verified["sha256"], expected_sha)
                self.assertFalse(verified["deleted"])

                # Replacement race 1: atomically replace binary on disk with modified content while running.
                swapped = tmp / "swapped-bin"
                swapped.write_bytes(launched.read_bytes() + b"\x00tamper")
                swapped.chmod(0o755)
                os.replace(swapped, launched)
                with self.assertRaisesRegex(ValueError, "deleted or replaced|identity|SHA-256"):
                    verify_running_image_identity(proc.pid, launched, expected_sha)

                # Confirm inspect_running_image still hashes the ORIGINAL running image bytes!
                still_running = inspect_running_image(proc.pid)
                self.assertEqual(still_running["sha256"], expected_sha)
                self.assertTrue(still_running["deleted"])
            finally:
                proc.terminate()
                proc.wait(timeout=5)

    @unittest.skipUnless(sys.platform == "linux", "Linux /proc/<pid>/exe rename-aside race test")
    def test_live_rename_aside_replacement_with_identical_bytes_is_rejected_by_inode(self) -> None:
        sleep_src = Path(shutil.which("sleep") or "/usr/bin/sleep").resolve()
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            launched = tmp / "runner-bin"
            shutil.copy2(sleep_src, launched)
            launched.chmod(0o755)
            expected_sha = hashlib.sha256(launched.read_bytes()).hexdigest()

            proc = subprocess.Popen([str(launched), "30"])
            try:
                # Rename original aside (stays linked, so exe_link has NO "(deleted)" suffix)
                # and put a byte-identical copy with a new inode at the original path.
                backup = tmp / "runner-bin.orig"
                clone = tmp / "runner-bin.clone"
                shutil.copy2(launched, clone)
                clone.chmod(stat.S_IMODE(os.stat(launched).st_mode))
                os.rename(launched, backup)
                os.rename(clone, launched)

                with self.assertRaisesRegex(ValueError, "identity"):
                    verify_running_image_identity(proc.pid, launched, expected_sha)
            finally:
                proc.terminate()
                proc.wait(timeout=5)

    def test_attestation_rejects_deleted_or_mismatched_running_image_record(self) -> None:
        priv, pub = generate_ed25519_keypair()
        with tempfile.TemporaryDirectory() as folder:
            fx = AttestedFixture(Path(folder), priv, pub)
            good_runner = {"pid": 10001, "dev": 42, "inode": 1001, "sha256": "e" * 64, "deleted": False}
            good_desktop = {"pid": 10002, "dev": 42, "inode": 1002, "sha256": "f" * 64, "deleted": False}
            ok = fx.write_attested_receipt(
                payload_overrides={
                    "clean_env_verified": True,
                    "execution": {
                        "runner_sha256": "e" * 64,
                        "desktop_sha256": "f" * 64,
                        "runner_running_image": good_runner,
                        "desktop_running_image": good_desktop,
                    },
                }
            )
            verify_receipt(fx.root, ok, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)

            deleted_img = dict(good_runner, deleted=True)
            bad = fx.write_attested_receipt(
                payload_overrides={
                    "execution": {
                        "runner_sha256": "e" * 64,
                        "desktop_sha256": "f" * 64,
                        "runner_running_image": deleted_img,
                        "desktop_running_image": good_desktop,
                    }
                }
            )
            with self.assertRaisesRegex(ValueError, "deleted"):
                verify_receipt(fx.root, bad, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)

    def test_descendant_process_ids_walks_full_tree_and_guards_cycles(self) -> None:
        graph = {100: [200, 201], 200: [300], 300: [400, 100], 400: [200]}
        found = descendant_process_ids(100, children_of=lambda pid: graph.get(pid, []))
        self.assertEqual(found, [200, 201, 300, 400])
        self.assertEqual(descendant_process_ids(0, children_of=lambda pid: [1]), [])
        self.assertEqual(descendant_process_ids(True, children_of=lambda pid: [1]), [])  # type: ignore[arg-type]

    def test_find_live_desktop_child_pid_discovers_grandchild_in_fake_proc_root(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            desktop_bin = _make_executable(root / "oblikovati", _fake_elf(b"desktop"))
            helper_bin = _make_executable(root / "helper", _fake_elf(b"helper"))
            proc_root = root / "proc"
            (proc_root / "200").mkdir(parents=True)
            (proc_root / "300").mkdir(parents=True)
            (proc_root / "200" / "exe").symlink_to(helper_bin)
            (proc_root / "300" / "exe").symlink_to(desktop_bin)
            pid = find_live_desktop_child_pid(
                100, desktop_bin, proc_root=proc_root, descendants_of=lambda _: [200, 300]
            )
            self.assertEqual(pid, 300)

    def test_verify_desktop_binary_image_rejects_missing_or_invalid_pid(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            desktop_bin = _make_executable(Path(folder) / "oblikovati", _fake_elf(b"desktop"))
            desktop_sha = hashlib.sha256(desktop_bin.read_bytes()).hexdigest()
            for bad_pid in (None, 0, -3, True, False):
                with self.assertRaisesRegex(ValueError, "expected positive integer PID"):
                    verify_desktop_binary_image(desktop_bin, desktop_sha, desktop_pid=bad_pid)  # type: ignore[arg-type]


if __name__ == "__main__":
    unittest.main()
