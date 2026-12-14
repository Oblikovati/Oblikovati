# SPDX-License-Identifier: GPL-2.0-only
"""Ed25519 attestation signing and verification for native BDD provenance (#3978)."""

from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
import base64
import hashlib
import json
import re
import subprocess
import tempfile
from typing import Mapping

from provenance_host_audit import (
    audit_cargo_configs,
    audit_path_toolchain,
    audit_workspace_cargo_configs,
    check_clean_build_env,
    validate_cargo_config_toml,
)
from provenance_policy import (
    ATTESTATION_SCHEMA_V1,
    BuilderAuthority,
    TrustPolicy,
    parse_utc_timestamp,
    require_nonempty_str,
)

_DOMAIN_PREFIX = b"oblikovati-bdd-attestation-v1\n"
_SHA256_HEX_RE = re.compile(r"^[0-9a-f]{64}$")
_ENVELOPE_KEYS = frozenset({"schema", "key_id", "payload", "signature_b64"})
_VALID_CARGO_SCOPES = frozenset({"workspace", "ancestor", "cargo_home"})


@dataclass(frozen=True)
class AttestationCheckInput:
    """Inputs required to verify one signed builder attestation against a TrustPolicy (#3978)."""

    root: Path
    receipt: Mapping[str, object]
    envelope: object
    policy: TrustPolicy
    row: Mapping[str, object]
    source_revision: str
    app_commit: str
    now_utc: datetime | None = None


def canonical_payload_bytes(payload: Mapping[str, object]) -> bytes:
    """Serialize attestation payload deterministically; example: canonical_payload_bytes(payload)."""
    encoded = json.dumps(payload, sort_keys=True, separators=(",", ":"), ensure_ascii=True)
    return _DOMAIN_PREFIX + encoded.encode("utf-8")


def sign_attestation(
    payload: Mapping[str, object],
    private_key_pem: str,
    key_id: str,
    schema: str = ATTESTATION_SCHEMA_V1,
) -> dict[str, object]:
    """Sign an attestation payload with an Ed25519 PEM key; example: sign_attestation(payload, pem, 'ci-1')."""
    message = canonical_payload_bytes(payload)
    with tempfile.TemporaryDirectory(prefix="obk-attest-sign-") as folder:
        tmp = Path(folder)
        key_path, msg_path, sig_path = tmp / "key.pem", tmp / "msg.bin", tmp / "sig.bin"
        key_path.write_text(private_key_pem, encoding="utf-8")
        msg_path.write_bytes(message)
        subprocess.run(
            ["openssl", "pkeyutl", "-sign", "-inkey", str(key_path), "-rawin", "-in", str(msg_path), "-out", str(sig_path)],
            check=True,
            capture_output=True,
        )
        signature = base64.b64encode(sig_path.read_bytes()).decode("ascii")
    return {"schema": schema, "key_id": key_id, "payload": dict(payload), "signature_b64": signature}


def _verify_ed25519(public_key_pem: str, message: bytes, signature_b64: str) -> None:
    try:
        signature = base64.b64decode(signature_b64, validate=True)
    except ValueError as error:
        raise ValueError(f"attestation signature_b64: expected valid base64 ({error})") from error
    if len(signature) != 64:
        raise ValueError(f"attestation signature length {len(signature)}: expected 64-byte Ed25519 signature")
    with tempfile.TemporaryDirectory(prefix="obk-attest-verify-") as folder:
        tmp = Path(folder)
        key_path, msg_path, sig_path = tmp / "pub.pem", tmp / "msg.bin", tmp / "sig.bin"
        key_path.write_text(public_key_pem, encoding="utf-8")
        msg_path.write_bytes(message)
        sig_path.write_bytes(signature)
        result = subprocess.run(
            ["openssl", "pkeyutl", "-verify", "-pubin", "-inkey", str(key_path), "-rawin", "-in", str(msg_path), "-sigfile", str(sig_path)],
            capture_output=True,
            text=True,
        )
    if result.returncode != 0:
        raise ValueError(f"attestation Ed25519 signature: verification failed ({result.stderr.strip()})")


def _require_sha256_hex(mapping: Mapping[str, object], key: str, label: str) -> str:
    value = require_nonempty_str(mapping, key, label)
    if not _SHA256_HEX_RE.fullmatch(value):
        raise ValueError(f"{label}.{key} {value!r}: expected 64 lowercase hex characters")
    return value


def _check_authority(
    policy: TrustPolicy, key_id: str, issued_at: datetime, now_utc: datetime
) -> BuilderAuthority:
    authority = policy.builders.get(key_id)
    if authority is None:
        raise ValueError(f"attestation key_id {key_id!r}: expected an approved builder key")
    if authority.revoked:
        raise ValueError(f"attestation key_id {key_id!r}: builder key is revoked")
    if issued_at < authority.not_before or issued_at > authority.not_after:
        raise ValueError(f"attestation issued_at {issued_at.isoformat()}: outside key validity window")
    if now_utc < authority.not_before or now_utc > authority.not_after:
        raise ValueError(f"attestation key_id {key_id!r}: builder authority expired or not yet active")
    return authority


def _check_build_environment(root: Path, payload: Mapping[str, object]) -> None:
    env = payload.get("build_env")
    check_clean_build_env(env)  # type: ignore[arg-type]
    if payload.get("network_isolated") is not True:
        raise ValueError(f"attestation network_isolated {payload.get('network_isolated')!r}: expected True")
    if payload.get("ignored_files_excluded") is not True:
        raise ValueError(f"attestation ignored_files_excluded {payload.get('ignored_files_excluded')!r}: expected True")
    if payload.get("clean_env_verified") is not True:
        raise ValueError(
            f"attestation clean_env_verified {payload.get('clean_env_verified')!r}: expected True"
        )
    _check_attested_cargo_configs(root, payload)
    _check_required_toolchain_audit(payload)


def _verify_cargo_config_content(content: object, path: str, scope: str, digest: str) -> None:
    if not isinstance(content, str):
        raise ValueError(f"attestation cargo_configs content for {path!r}: expected UTF-8 string")
    actual = hashlib.sha256(content.encode("utf-8")).hexdigest()
    if actual != digest:
        raise ValueError(f"attestation cargo_configs sha256 {digest!r}: expected content digest {actual!r}")
    validate_cargo_config_toml(content, path, scope)


def _check_attested_cargo_config_entry(
    entry: object, committed_digests: frozenset[str]
) -> tuple[str, str]:
    if not isinstance(entry, dict):
        raise ValueError(f"attestation cargo_configs entry {entry!r}: expected JSON object")
    path = require_nonempty_str(entry, "path", "attestation.cargo_configs")
    scope = require_nonempty_str(entry, "scope", "attestation.cargo_configs")
    if scope not in _VALID_CARGO_SCOPES:
        raise ValueError(f"attestation cargo_configs scope {scope!r}: expected one of {sorted(_VALID_CARGO_SCOPES)!r}")
    digest = _require_sha256_hex(entry, "sha256", "attestation.cargo_configs")
    content = entry.get("content")
    if content is not None:
        _verify_cargo_config_content(content, path, scope, digest)
    elif scope != "workspace" or digest not in committed_digests:
        raise ValueError(f"attestation cargo_configs {path!r} ({scope}): missing verifiable Cargo config content")
    return scope, digest


def _check_attested_cargo_configs(root: Path, payload: Mapping[str, object]) -> None:
    entries = payload.get("cargo_configs")
    if not isinstance(entries, list):
        raise ValueError(
            f"attestation cargo_configs {entries!r}: expected list of audited Cargo config records"
        )
    committed = audit_workspace_cargo_configs(root)
    committed_digests = frozenset(str(item["sha256"]) for item in committed)
    attested_workspace_digests: set[str] = set()
    for entry in entries:
        scope, digest = _check_attested_cargo_config_entry(entry, committed_digests)
        if scope == "workspace":
            attested_workspace_digests.add(digest)
    missing = sorted(committed_digests - attested_workspace_digests)
    if missing:
        raise ValueError(
            f"attestation cargo_configs: committed workspace Cargo config digest(s) {missing!r} not attested"
        )


def _check_required_toolchain_audit(payload: Mapping[str, object]) -> None:
    toolchain = payload.get("toolchain")
    if not isinstance(toolchain, dict) or not toolchain:
        raise ValueError(
            f"attestation toolchain {toolchain!r}: expected non-empty tool-to-identity mapping"
        )
    for required_tool in ("rustc", "cargo"):
        if required_tool not in toolchain:
            raise ValueError(
                f"attestation toolchain {sorted(toolchain)!r}: missing required {required_tool!r} digest"
            )
    for tool, entry in sorted(toolchain.items()):
        if tool in ("sccache", "distcc"):
            raise ValueError(f"attestation toolchain {tool!r}: forbidden wrapper binary recorded")
        if not isinstance(entry, dict):
            raise ValueError(f"attestation toolchain.{tool} {entry!r}: expected identity object")
        _require_sha256_hex(entry, "sha256", f"attestation.toolchain.{tool}")


def _check_builder_policy_match(
    authority: BuilderAuthority, payload: Mapping[str, object], receipt: Mapping[str, object]
) -> None:
    if payload.get("builder_id") != authority.key_id:
        raise ValueError(f"attestation builder_id {payload.get('builder_id')!r}: expected {authority.key_id!r}")
    for field, allowed in (
        ("platform", authority.allowed_platforms),
        ("build_image_digest", authority.allowed_build_images),
        ("runtime_image_digest", authority.allowed_runtime_images),
        ("renderer", authority.allowed_renderers),
    ):
        value = require_nonempty_str(payload, field, "attestation")
        if value not in allowed:
            raise ValueError(f"attestation {field} {value!r}: not in policy allowlist {list(allowed)!r}")
    receipt_env = receipt.get("environment")
    if not isinstance(receipt_env, dict) or receipt_env.get("renderer") != payload.get("renderer"):
        raise ValueError(f"attestation renderer {payload.get('renderer')!r}: expected receipt renderer match")


def _check_execution_binding(
    payload: Mapping[str, object], runner_sha: str, desktop_sha: str
) -> None:
    execution = payload.get("execution")
    if not isinstance(execution, dict):
        raise ValueError(f"attestation execution {execution!r}: expected execution observation object")
    if execution.get("runner_sha256") != runner_sha:
        raise ValueError(f"attestation execution runner_sha256: mismatch against built runner {runner_sha!r}")
    if execution.get("desktop_sha256") != desktop_sha:
        raise ValueError(f"attestation execution desktop_sha256: mismatch against built desktop {desktop_sha!r}")
    _check_required_running_image(execution, "runner_running_image", runner_sha)
    _check_required_running_image(execution, "desktop_running_image", desktop_sha)


def _check_build_and_runner_binding(
    root: Path, payload: Mapping[str, object], app_commit: str
) -> None:
    if payload.get("source_commit") != app_commit:
        raise ValueError(f"attestation source_commit {payload.get('source_commit')!r}: expected {app_commit!r}")
    _require_sha256_hex(payload, "source_tree_sha256", "attestation")
    _require_sha256_hex(payload, "dependency_tree_sha256", "attestation")
    recorded_lock = _require_sha256_hex(payload, "cargo_lock_sha256", "attestation")
    actual_lock = hashlib.sha256((root / "Cargo.lock").read_bytes()).hexdigest()
    if recorded_lock != actual_lock:
        raise ValueError(f"attestation cargo_lock_sha256 {recorded_lock!r}: expected {actual_lock!r}")
    runner_sha = _require_sha256_hex(payload, "runner_sha256", "attestation")
    desktop_sha = _require_sha256_hex(payload, "desktop_sha256", "attestation")
    _check_execution_binding(payload, runner_sha, desktop_sha)


def _require_nonneg_int(record: Mapping[str, object], key: str, field: str) -> None:
    val = record.get(field)
    if isinstance(val, bool) or not isinstance(val, int) or val < 0:
        raise ValueError(f"attestation execution.{key}.{field} {val!r}: expected non-negative integer")


def _check_required_running_image(
    execution: Mapping[str, object], key: str, expected_sha256: str
) -> None:
    record = execution.get(key)
    if not isinstance(record, dict) or not record:
        raise ValueError(f"attestation execution.{key} {record!r}: expected non-empty running-image object")
    pid = record.get("pid")
    if isinstance(pid, bool) or not isinstance(pid, int) or pid <= 0:
        raise ValueError(
            f"attestation execution.{key}.pid {pid!r}: expected positive integer PID from /proc/<pid>/exe verification"
        )
    if record.get("deleted") is not False:
        raise ValueError(f"attestation execution.{key}.deleted {record.get('deleted')!r}: expected False")
    if record.get("sha256") != expected_sha256:
        raise ValueError(f"attestation execution.{key}.sha256 {record.get('sha256')!r}: expected {expected_sha256!r}")
    _require_nonneg_int(record, key, "dev")
    _require_nonneg_int(record, key, "inode")


def _receipt_capture_digests(receipt: Mapping[str, object]) -> list[str]:
    if "captures" in receipt and isinstance(receipt["captures"], list):
        return [str(entry["artifact"]["sha256"]) for entry in receipt["captures"]]
    capture = receipt.get("capture")
    if isinstance(capture, dict) and isinstance(capture.get("sha256"), str):
        return [capture["sha256"]]
    raise ValueError("receipt captures: expected capture digest entries")


def _check_scenario_and_artifacts(
    payload: Mapping[str, object],
    receipt: Mapping[str, object],
    row: Mapping[str, object],
    source_revision: str,
) -> None:
    for key, expected in (
        ("scenario_id", row["id"]),
        ("scenario_revision", source_revision),
        ("source_sha256", row["source_sha256"]),
        ("exit_code", 0),
        ("cucumber_sha256", receipt["cucumber"]["sha256"]),
        ("source_report_sha256", receipt["source_report"]["sha256"]),
    ):
        if payload.get(key) != expected:
            raise ValueError(f"attestation {key} {payload.get(key)!r}: expected {expected!r}")
    if payload.get("capture_sha256s") != _receipt_capture_digests(receipt):
        raise ValueError("attestation capture_sha256s: mismatch against receipt captures")


def _parse_envelope_header(
    envelope: object, expected_schema: str
) -> tuple[str, str, dict[str, object]]:
    if not isinstance(envelope, dict) or set(envelope) != _ENVELOPE_KEYS:
        raise ValueError(f"attestation envelope: expected keys {sorted(_ENVELOPE_KEYS)}")
    if envelope["schema"] != expected_schema:
        raise ValueError(f"attestation schema {envelope['schema']!r}: expected {expected_schema!r}")
    key_id = require_nonempty_str(envelope, "key_id", "attestation")
    signature_b64 = require_nonempty_str(envelope, "signature_b64", "attestation")
    payload = envelope["payload"]
    if not isinstance(payload, dict):
        raise ValueError(f"attestation payload {payload!r}: expected JSON object")
    return key_id, signature_b64, payload


def verify_attestation_envelope(check: AttestationCheckInput) -> None:
    """Verify a signed builder attestation against an external TrustPolicy (#3978); example: verify_attestation_envelope(AttestationCheckInput(root, receipt, env, policy, row, rev, commit))."""
    key_id, signature_b64, payload = _parse_envelope_header(
        check.envelope, check.policy.attestation_schema
    )
    issued_at = parse_utc_timestamp(payload.get("issued_at"), "attestation.issued_at")
    check_time = check.now_utc or datetime.now(timezone.utc)
    authority = _check_authority(check.policy, key_id, issued_at, check_time)
    _verify_ed25519(authority.public_key_pem, canonical_payload_bytes(payload), signature_b64)
    _check_build_environment(check.root, payload)
    _check_builder_policy_match(authority, payload, check.receipt)
    _check_build_and_runner_binding(check.root, payload, check.app_commit)
    _check_scenario_and_artifacts(payload, check.receipt, check.row, check.source_revision)


def summarize_verified_attestation(envelope: Mapping[str, object]) -> dict[str, object]:
    """Build a deterministic summary of a verified attestation envelope; example: summarize_verified_attestation(env)."""
    payload = envelope.get("payload")
    if not isinstance(payload, Mapping):
        raise ValueError(f"attestation payload {payload!r}: expected JSON object")
    toolchain = payload.get("toolchain")
    cargo_configs = payload.get("cargo_configs")
    return {
        "schema": envelope.get("schema"),
        "key_id": envelope.get("key_id"),
        "builder_id": payload.get("builder_id"),
        "issued_at": payload.get("issued_at"),
        "platform": payload.get("platform"),
        "renderer": payload.get("renderer"),
        "source_commit": payload.get("source_commit"),
        "runner_sha256": payload.get("runner_sha256"),
        "desktop_sha256": payload.get("desktop_sha256"),
        "cargo_config_count": len(cargo_configs) if isinstance(cargo_configs, list) else 0,
        "toolchain_tools": sorted(str(name) for name in toolchain) if isinstance(toolchain, Mapping) else [],
    }


def audit_capture_host_provenance(
    workspace_root: Path,
    build_env: Mapping[str, str],
    allowed_tool_prefixes: tuple[Path, ...] | None = None,
) -> dict[str, object]:
    """Audit capture build env, Cargo configs, and PATH toolchain fail-closed (#3978); example: audit_capture_host_provenance(source, env)."""
    check_clean_build_env(build_env)
    cargo_configs = audit_cargo_configs(workspace_root, env=build_env)
    toolchain = audit_path_toolchain(
        build_env.get("PATH", ""), allowed_prefixes=allowed_tool_prefixes
    )
    return {
        "clean_env_verified": True,
        "cargo_configs": cargo_configs,
        "toolchain": toolchain,
    }
