#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-only
"""Run one pinned native scenario and prepare evidence for visual review."""

import argparse
import contextlib
from dataclasses import dataclass
from datetime import datetime
from functools import partial
import json
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Callable, Mapping, TextIO

from behavior_capture import CaptureRequest, capture_receipt
from behavior_evidence import locked_revision
from behavior_ledger import (
    CLASSIFICATIONS,
    INVENTORY,
    ROOT,
    application_state,
    index_rows,
    read_json,
    require_object,
    validate_classification,
    verify_inputs,
)
from capture_build_environment import capture_build_environment, reject_ancestor_cargo_configs
from capture_dependency_stage import require_same_capture_lock, stage_capture_dependencies
from capture_inventory import isolated_inventory
from capture_manifest_check import read_capture_manifests, require_same_manifests
from capture_source_config import read_capture_source_config, require_same_source_config
from committed_build_source import materialize_source
from desktop_image_watcher import DesktopImageWatcher
from provenance_attestation import (
    AttestationCheckInput,
    audit_capture_host_provenance,
    summarize_verified_attestation,
    verify_attestation_envelope,
)
from provenance_host_audit import (
    find_live_desktop_child_pid,
    verify_on_disk_binary_identity,
    verify_running_image_identity,
)
from provenance_policy import TrustPolicy, load_trust_policy


@dataclass(frozen=True)
class AttestedBinaryBindings:
    """Attested runner and desktop executables verified before and during execution (#3966)."""

    runner_binary: Path
    runner_sha256: str
    desktop_binary: Path
    desktop_sha256: str


class NativeCargoRun:
    """Run the real native Cucumber test and retain its output; example: NativeCargoRun(root, 'application', commit)."""

    def __init__(
        self,
        root: Path,
        area: str,
        commit: str,
        launch: Callable[..., subprocess.Popen[str]] = subprocess.Popen,
        attested_binaries: AttestedBinaryBindings | None = None,
        verify_running_image: Callable[[int, Path, str], dict[str, object]] = verify_running_image_identity,
        desktop_pid_observer: Callable[[int], int | None] | None = None,
    ) -> None:
        self.root = root
        self.area = area
        self.commit = commit
        self.launch = launch
        self.attested_binaries = attested_binaries
        self.verify_running_image = verify_running_image
        self.desktop_pid_observer = desktop_pid_observer
        self.last_host_provenance: dict[str, object] | None = None
        self.last_running_image: dict[str, object] | None = None
        self.last_desktop_image: dict[str, object] | None = None

    def __call__(self, reports: Path, environment: dict[str, str]) -> int:
        log = reports / "native-test.log"
        if log.exists() or log.is_symlink():
            raise FileExistsError(f"native log {log}: expected a new file")
        with tempfile.TemporaryDirectory(prefix="oblikovati-capture-build-") as folder:
            return self._build_from_export(Path(folder), environment, log)

    def _build_from_export(self, folder: Path, environment: dict[str, str], log: Path) -> int:
        source = folder / "source"
        materialize_source(self.root, self.commit, source)
        reject_ancestor_cargo_configs(source)
        source_config = read_capture_source_config(source)
        manifests = read_capture_manifests(source)
        build_environment = capture_build_environment(folder, environment)
        self.last_host_provenance = audit_capture_host_provenance(source, build_environment)
        lock = stage_capture_dependencies(source, environment, build_environment)
        with tempfile.TemporaryFile(mode="w+", encoding="utf-8") as output:
            status = self._stream_native(source, build_environment, output)
            self._verify_post_run_invariants(source, build_environment, source_config, manifests, lock)
            output.seek(0)
            with log.open("x", encoding="utf-8") as destination:
                shutil.copyfileobj(output, destination)
        return status

    def _verify_post_run_invariants(
        self,
        source: Path,
        build_environment: dict[str, str],
        source_config: dict[str, object],
        manifests: dict[str, object],
        lock: str,
    ) -> None:
        reject_ancestor_cargo_configs(source)
        self.last_host_provenance = audit_capture_host_provenance(source, build_environment)
        require_same_source_config(source, source_config)
        require_same_manifests(source, manifests)
        require_same_capture_lock(source, lock)

    def _prepare_launch(self, source: Path, environment: dict[str, str]) -> tuple[list[str], dict[str, str]]:
        self.last_running_image = None
        self.last_desktop_image = None
        if self.attested_binaries is None:
            return native_command(self.area, source), environment
        bindings = self.attested_binaries
        verify_on_disk_binary_identity(bindings.runner_binary, bindings.runner_sha256)
        verify_on_disk_binary_identity(bindings.desktop_binary, bindings.desktop_sha256)
        run_env = dict(environment, OBK_BDD_BIN=str(bindings.desktop_binary))
        return direct_runner_command(bindings.runner_binary, self.area), run_env

    def _verify_child_running_image(self, child: object) -> int | None:
        if self.attested_binaries is None:
            return None
        pid = getattr(child, "pid", None)
        if isinstance(pid, bool) or not isinstance(pid, int) or pid <= 0:
            raise ValueError(f"native runner pid {pid!r}: expected positive process id for running-image check")
        bindings = self.attested_binaries
        self.last_running_image = self.verify_running_image(
            pid, bindings.runner_binary, bindings.runner_sha256
        )
        return pid

    def _make_desktop_watcher(self, runner_pid: int | None) -> DesktopImageWatcher | None:
        if runner_pid is None or self.attested_binaries is None:
            return None
        bindings = self.attested_binaries
        observe = (
            self.desktop_pid_observer
            if self.desktop_pid_observer is not None
            else partial(find_live_desktop_child_pid, desktop_binary=bindings.desktop_binary)
        )
        return DesktopImageWatcher(
            runner_pid, bindings.desktop_binary, bindings.desktop_sha256, self.verify_running_image, observe
        )

    def _drain_child_output(
        self, child: subprocess.Popen[str], output: TextIO, watcher: DesktopImageWatcher | None
    ) -> int:
        if child.stdout is None:
            raise ValueError("native runner stdout: expected a readable pipe")
        for line in child.stdout:
            if watcher is not None:
                watcher.poll_once()
            output.write(line)
            print(line, end="", flush=True)
        if watcher is not None:
            watcher.poll_once()
        return child.wait()

    def _stream_native(self, source: Path, environment: dict[str, str], output: TextIO) -> int:
        command, run_env = self._prepare_launch(source, environment)
        with self.launch(
            command, cwd=source, env=run_env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True
        ) as child:
            watcher = self._make_desktop_watcher(self._verify_child_running_image(child))
            with watcher if watcher is not None else contextlib.nullcontext():
                status = self._drain_child_output(child, output, watcher)
        if watcher is not None and self.attested_binaries is not None:
            self.last_desktop_image = watcher.finalize(status)
            verify_on_disk_binary_identity(
                self.attested_binaries.desktop_binary, self.attested_binaries.desktop_sha256
            )
        return status


def runner_test_name(area: str) -> str:
    """Return the native test function name for a BDD area; example: runner_test_name('sketch')."""
    if area not in ("application", "sketch", "solid-model", "drawing"):
        raise ValueError(
            f"scenario area {area!r}: expected application, sketch, solid-model, or drawing"
        )
    return (
        "sketch_scenarios_use_the_native_window"
        if area == "sketch"
        else "application_scenarios_use_the_native_window"
    )


def native_package_target(source: Path | None) -> tuple[str, str]:
    """Select the Cargo package and test target flag; example: native_package_target(Path('.'))."""
    use_bdd = source is not None and (source / "crates/bdd/Cargo.toml").is_file()
    return ("oblikovati-bdd", "--test=bdd_suite") if use_bdd else ("oblikovati-head", "--lib")


def native_command(area: str, source: Path | None = None) -> list[str]:
    """Choose the unattested Cargo runner command for area; example: native_command('sketch')."""
    runner = runner_test_name(area)
    package, target = native_package_target(source)
    return ["cargo", "test", "--locked", "-p", package, target, runner, "--", "--nocapture"]


def direct_runner_command(runner_binary: Path, area: str) -> list[str]:
    """Build direct execution args for a compiled test-runner binary (#3966); example: direct_runner_command(Path('/tmp/bdd'), 'application')."""
    return [str(runner_binary), "--exact", runner_test_name(area), "--nocapture"]


def _artifact_matches_target(record: Mapping[str, object], package: str, want_kind: str) -> Path | None:
    if record.get("reason") != "compiler-artifact":
        return None
    profile = record.get("profile")
    target = record.get("target")
    executable = record.get("executable")
    if not isinstance(profile, dict) or not profile.get("test") or not isinstance(executable, str):
        return None
    if not isinstance(target, dict) or not isinstance(target.get("kind"), list):
        return None
    if want_kind not in target["kind"]:
        return None
    pkg_id = str(record.get("package_id", ""))
    target_name = str(target.get("name", ""))
    if package not in pkg_id and target_name != package.replace("-", "_"):
        return None
    return Path(executable)


def compiled_test_binary_from_cargo_json(messages: str, package: str, target_flag: str) -> Path:
    """Extract the unique compiled test executable from cargo JSON output (#3966); example: compiled_test_binary_from_cargo_json(out, 'oblikovati-head', '--lib')."""
    want_kind = "test" if target_flag.startswith("--test") else "lib"
    want_name = target_flag.split("=", 1)[1] if target_flag.startswith("--test=") else None
    matches: list[Path] = []
    for line in messages.splitlines():
        found = _parse_artifact_line(line, package, want_kind, want_name)
        if found is not None:
            matches.append(found)
    if len(matches) != 1:
        raise ValueError(f"compiled test binary for {package!r} ({target_flag}): expected 1 executable, got {matches!r}")
    return matches[0]


def _parse_artifact_line(
    line: str, package: str, want_kind: str, want_name: str | None = None
) -> Path | None:
    if not line.strip():
        return None
    parsed = json.loads(line)
    if not isinstance(parsed, dict):
        return None
    if want_name is not None:
        target = parsed.get("target")
        if not isinstance(target, dict) or target.get("name") != want_name:
            return None
    return _artifact_matches_target(parsed, package, want_kind)


def compile_native_runner_binary(
    area: str, source: Path, environment: Mapping[str, str]
) -> Path:
    """Compile and locate the actual test-runner executable without executing cargo as the runner (#3966); example: compile_native_runner_binary('application', source, env)."""
    runner_test_name(area)
    package, target = native_package_target(source)
    cmd = ["cargo", "test", "--locked", "--no-run", "--message-format=json", "-p", package, target]
    result = subprocess.run(cmd, cwd=source, env=dict(environment), check=True, capture_output=True, text=True)
    return compiled_test_binary_from_cargo_json(result.stdout, package, target)


def find_scenario(
    inventory: Mapping[str, object],
    classifications: Mapping[str, object],
    identifier: str,
) -> dict[str, object]:
    """Select a reviewed scenario with unchanged source; example: find_scenario(inventory, classes, 'scenario:...')."""
    if classifications.get("version") != 1:
        raise ValueError(f"classification version {classifications.get('version')!r}: expected 1")
    scenarios = index_rows(inventory.get("scenarios"), "inventory scenarios")
    reviewed = index_rows(classifications.get("scenarios"), "classifications")
    if identifier not in scenarios or identifier not in reviewed:
        raise ValueError(f"scenario {identifier!r}: expected an inventoried and reviewed classification")
    row, classification = scenarios[identifier], reviewed[identifier]
    require_current_classification(inventory, row, classification, identifier)
    return dict(row)


def require_current_classification(
    inventory: Mapping[str, object],
    row: Mapping[str, object],
    classification: Mapping[str, object],
    identifier: str,
) -> None:
    """Refuse blocked or stale reviewed source; example: require_current_classification(inventory, row, classification, id)."""
    validate_classification(classification)
    if (
        row.get("capture_only")
        or row.get("capture_host_only")
        or row.get("source_error")
        or classification["state"] in ("blocked", "excluded")
    ):
        raise ValueError(f"scenario {identifier!r}: expected valid, non-blocked source")
    expected = (inventory.get("source_revision"), row.get("source_sha256"))
    actual = (classification.get("source_revision"), classification.get("source_sha256"))
    if actual != expected:
        raise ValueError(f"scenario {identifier!r} source {actual!r}: expected current {expected!r}")


def receipt_destination(root: Path, value: Path) -> Path:
    """Keep published receipts within their tracked directory; example: receipt_destination(root, Path('architecture/rust-port/receipts/run'))."""
    parent = (root / "architecture/rust-port/receipts").resolve()
    destination = (root / value).resolve()
    if destination == parent or not destination.is_relative_to(parent):
        raise ValueError(f"receipt destination {destination}: expected a new directory under {parent}")
    return destination


def prepare_request(
    checkout: Path,
    identifier: str,
    destination: Path,
    renderer: str,
    capture: str | None,
) -> CaptureRequest:
    """Validate the pinned inputs and construct one native run; example: prepare_request(checkout, scenario_id, dest, 'Vulkan', None)."""
    require_renderer(renderer)
    verified = verified_run_inputs(checkout, identifier)
    return configured_request(checkout, destination, renderer, capture, verified)


def configured_request(
    checkout: Path,
    destination: Path,
    renderer: str,
    capture: str | None,
    verified: tuple[dict[str, object], dict[str, object], str],
) -> CaptureRequest:
    """Assemble verified run settings; example: configured_request(checkout, dest, renderer, None, verified)."""
    inventory, row, commit = verified
    return CaptureRequest(
        ROOT, checkout, receipt_destination(ROOT, destination), row,
        str(inventory["source_revision"]), commit, platform.system(), renderer, capture,
    )


def require_renderer(renderer: str) -> None:
    """Require a recorded rendering environment; example: require_renderer('Vulkan Lavapipe')."""
    if not renderer.strip():
        raise ValueError(f"renderer {renderer!r}: expected a nonempty renderer description")


def verified_run_inputs(
    checkout: Path, identifier: str
) -> tuple[dict[str, object], dict[str, object], str]:
    """Pin source, lockfile and clean application state; example: verified_run_inputs(checkout, scenario_id)."""
    commit, clean = application_state(ROOT)
    if not clean:
        raise ValueError(f"application commit {commit}: expected clean application inputs before a native run")
    inventory = require_object(read_json(INVENTORY), "inventory")
    verify_inputs(ROOT, checkout, inventory, partial(isolated_inventory, commit=commit))
    classifications = require_object(read_json(CLASSIFICATIONS), "classifications")
    row = find_scenario(inventory, classifications, identifier)
    row["api_revision"] = locked_revision(ROOT, "oblikovati-api")
    row["kernel_revision"] = locked_revision(ROOT, "martensite-tkernel")
    if application_state(ROOT) != (commit, True):
        raise ValueError(f"application commit {commit}: expected unchanged clean inputs after inventory")
    return inventory, row, commit


def load_capture_attestation_inputs(
    attestation_path: Path | None,
    trust_policy_path: Path | None,
    runner_binary: Path | None,
    desktop_binary: Path | None = None,
) -> tuple[dict[str, object], TrustPolicy, AttestedBinaryBindings] | None:
    """Load paired attestation, trust policy, and fail-closed binary bindings (#3978, #3966); example: load_capture_attestation_inputs(att, pol, runner, desktop)."""
    if attestation_path is None and trust_policy_path is None:
        if runner_binary is not None or desktop_binary is not None:
            raise ValueError("--runner-binary and --desktop-binary require both --attestation and --trust-policy")
        return None
    if attestation_path is None or trust_policy_path is None:
        raise ValueError("capture attestation verification requires both --attestation and --trust-policy")
    if runner_binary is None or desktop_binary is None:
        raise ValueError("capture attestation verification requires both --runner-binary and --desktop-binary (#3966)")
    policy = load_trust_policy(trust_policy_path)
    envelope = require_object(read_json(attestation_path), "attestation")
    bindings = _resolve_attested_binary_bindings(envelope, runner_binary, desktop_binary)
    return envelope, policy, bindings


def _resolve_attested_binary_bindings(
    envelope: Mapping[str, object], runner_binary: Path, desktop_binary: Path
) -> AttestedBinaryBindings:
    payload = envelope.get("payload")
    if not isinstance(payload, Mapping):
        raise ValueError("attestation payload: expected JSON object for binary SHA-256 bindings")
    runner_sha = payload.get("runner_sha256")
    desktop_sha = payload.get("desktop_sha256")
    if not isinstance(runner_sha, str) or not runner_sha:
        raise ValueError("attestation payload.runner_sha256: expected string SHA-256 for --runner-binary check")
    if not isinstance(desktop_sha, str) or not desktop_sha:
        raise ValueError("attestation payload.desktop_sha256: expected string SHA-256 for --desktop-binary check")
    return AttestedBinaryBindings(runner_binary, runner_sha, desktop_binary, desktop_sha)


def verify_capture_attestation_result(
    root: Path,
    request: CaptureRequest,
    receipt_ref: Mapping[str, str],
    envelope: Mapping[str, object],
    policy: TrustPolicy,
    now_utc: datetime | None = None,
) -> dict[str, object]:
    """Verify the produced capture receipt against a signed builder attestation; example: verify_capture_attestation_result(root, req, ref, env, pol)."""
    receipt_path = root / receipt_ref["path"]
    receipt = require_object(read_json(receipt_path), "receipt")
    verify_attestation_envelope(
        AttestationCheckInput(
            root, receipt, envelope, policy, request.row,
            request.source_revision, request.application_commit, now_utc=now_utc,
        )
    )
    return summarize_verified_attestation(envelope)


def build_capture_output(
    receipt_ref: Mapping[str, str],
    attestation_summary: Mapping[str, object] | None,
    running_image: Mapping[str, object] | None,
    desktop_image: Mapping[str, object] | None = None,
) -> dict[str, object]:
    """Assemble JSON output for capture_cli with optional verified attestation summary; example: build_capture_output(ref, summary, img, desktop_img)."""
    payload: dict[str, object] = {
        "receipt": dict(receipt_ref),
        "review_required": True,
        "historical_only": attestation_summary is None,
    }
    if attestation_summary is not None:
        payload["attestation"] = dict(attestation_summary)
    if running_image is not None:
        payload["running_image"] = dict(running_image)
    if desktop_image is not None:
        payload["desktop_image"] = dict(desktop_image)
    return payload


def _parse_capture_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checkout", required=True, type=Path)
    parser.add_argument("--scenario-id", required=True)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--renderer", required=True)
    parser.add_argument("--capture", help="PNG filename for an ordinary scenario when the run creates multiple captures")
    parser.add_argument("--attestation", type=Path, help="Signed Ed25519 builder attestation JSON (#3978)")
    parser.add_argument("--trust-policy", type=Path, help="External builder trust policy JSON (#3978)")
    parser.add_argument("--runner-binary", type=Path, help="Compiled test-runner binary verified against /proc/<pid>/exe and runner_sha256 (#3966)")
    parser.add_argument("--desktop-binary", type=Path, help="Built oblikovati desktop binary verified on disk and /proc/<pid>/exe against desktop_sha256 (#3966)")
    return parser.parse_args()


def main() -> None:
    """Run the command-line workflow; example: capture_cli.py --checkout path --scenario-id id --output path --renderer Vulkan."""
    args = _parse_capture_args()
    attested = load_capture_attestation_inputs(
        args.attestation, args.trust_policy, args.runner_binary, args.desktop_binary
    )
    request = prepare_request(args.checkout, args.scenario_id, args.output, args.renderer, args.capture)
    bindings = attested[2] if attested is not None else None
    runner = NativeCargoRun(ROOT, str(request.row["area"]), request.application_commit, attested_binaries=bindings)
    result = capture_receipt(request, runner, application_state)
    summary = (
        verify_capture_attestation_result(ROOT, request, result, attested[0], attested[1])
        if attested is not None
        else None
    )
    output = build_capture_output(result, summary, runner.last_running_image, runner.last_desktop_image)
    print(json.dumps(output, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"native receipt: {error}", file=sys.stderr)
        raise SystemExit(1) from error
