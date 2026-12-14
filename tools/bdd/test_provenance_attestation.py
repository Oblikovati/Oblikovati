# SPDX-License-Identifier: GPL-2.0-only
"""Tests for external trust policy and Ed25519 BDD build provenance attestation (#3978)."""

from datetime import datetime, timezone
from pathlib import Path
import copy
import hashlib
import json
import subprocess
import tempfile
import unittest

from behavior_evidence import StaleEvidence, check_receipt_integrity, verify_receipt
from behavior_ledger import reconcile_row, summarize
from provenance_attestation import AttestationCheckInput, sign_attestation, verify_attestation_envelope
from provenance_policy import ATTESTATION_SCHEMA_V1, TrustPolicy, load_trust_policy, parse_trust_policy
from test_behavior_evidence import EvidenceFixture

BUILD_IMAGE = "sha256:" + "1" * 64
RUNTIME_IMAGE = "sha256:" + "2" * 64
NOW = datetime(2026, 6, 15, 12, 0, 0, tzinfo=timezone.utc)


def generate_ed25519_keypair() -> tuple[str, str]:
    """Generate a temporary Ed25519 keypair via OpenSSL for unit tests."""
    with tempfile.TemporaryDirectory(prefix="obk-test-key-") as folder:
        tmp = Path(folder)
        priv, pub = tmp / "priv.pem", tmp / "pub.pem"
        subprocess.run(["openssl", "genpkey", "-algorithm", "ED25519", "-out", str(priv)], check=True, capture_output=True)
        subprocess.run(["openssl", "pkey", "-in", str(priv), "-pubout", "-out", str(pub)], check=True, capture_output=True)
        return priv.read_text(encoding="utf-8"), pub.read_text(encoding="utf-8")


class AttestedFixture:
    """Reusable fixture pairing a valid EvidenceFixture with a signed builder attestation."""

    def __init__(self, root: Path, priv_pem: str, pub_pem: str) -> None:
        self.root = root
        self.priv_pem = priv_pem
        self.pub_pem = pub_pem
        self.evidence = EvidenceFixture(root)
        self.base_receipt_ref = self.evidence.receipt()
        self.receipt_data = json.loads((root / "receipt.json").read_text(encoding="utf-8"))

    def policy_dict(self, **builder_overrides: object) -> dict[str, object]:
        builder: dict[str, object] = {
            "key_id": "ci-builder-linux-1",
            "public_key_pem": self.pub_pem,
            "revoked": False,
            "not_before": "2026-01-01T00:00:00Z",
            "not_after": "2027-01-01T00:00:00Z",
            "allowed_platforms": ["linux-x86_64"],
            "allowed_build_images": [BUILD_IMAGE],
            "allowed_runtime_images": [RUNTIME_IMAGE],
            "allowed_renderers": ["Vulkan"],
        }
        builder.update(builder_overrides)
        return {"version": 1, "attestation_schema": ATTESTATION_SCHEMA_V1, "builders": [builder]}

    def policy(self, **builder_overrides: object) -> TrustPolicy:
        return parse_trust_policy(self.policy_dict(**builder_overrides))

    def payload(self, **overrides: object) -> dict[str, object]:
        lock_sha = hashlib.sha256((self.root / "Cargo.lock").read_bytes()).hexdigest()
        data: dict[str, object] = {
            "issued_at": "2026-06-15T11:55:00Z",
            "builder_id": "ci-builder-linux-1",
            "platform": "linux-x86_64",
            "build_image_digest": BUILD_IMAGE,
            "runtime_image_digest": RUNTIME_IMAGE,
            "renderer": "Vulkan",
            "network_isolated": True,
            "ignored_files_excluded": True,
            "clean_env_verified": True,
            "build_env": {"CARGO_NET_OFFLINE": "true", "LC_ALL": "C"},
            "cargo_configs": [],
            "toolchain": {
                "rustc": {"sha256": "1" * 64},
                "cargo": {"sha256": "2" * 64},
            },
            "source_commit": "app",
            "source_tree_sha256": "c" * 64,
            "cargo_lock_sha256": lock_sha,
            "dependency_tree_sha256": "d" * 64,
            "runner_sha256": "e" * 64,
            "desktop_sha256": "f" * 64,
            "execution": {
                "runner_sha256": "e" * 64,
                "desktop_sha256": "f" * 64,
                "runner_running_image": {
                    "pid": 10001,
                    "dev": 42,
                    "inode": 1001,
                    "sha256": "e" * 64,
                    "deleted": False,
                },
                "desktop_running_image": {
                    "pid": 10002,
                    "dev": 42,
                    "inode": 1002,
                    "sha256": "f" * 64,
                    "deleted": False,
                },
            },
            "scenario_id": self.evidence.row["id"],
            "scenario_revision": "source",
            "source_sha256": self.evidence.row["source_sha256"],
            "exit_code": 0,
            "cucumber_sha256": self.receipt_data["cucumber"]["sha256"],
            "source_report_sha256": self.receipt_data["source_report"]["sha256"],
            "capture_sha256s": [self.receipt_data["capture"]["sha256"]],
        }
        data.update(overrides)
        return data

    def write_attested_receipt(
        self,
        payload_overrides: dict[str, object] | None = None,
        envelope_overrides: dict[str, object] | None = None,
        signing_key: str | None = None,
    ) -> dict[str, str]:
        envelope = sign_attestation(
            self.payload(**(payload_overrides or {})),
            signing_key or self.priv_pem,
            "ci-builder-linux-1",
        )
        envelope.update(envelope_overrides or {})
        attestation_ref = self.evidence.store("attestation.json", envelope)
        receipt = copy.deepcopy(self.receipt_data)
        receipt["attestation"] = attestation_ref
        return self.evidence.store("receipt.json", receipt)


class ProvenanceAttestationTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.priv_pem, cls.pub_pem = generate_ed25519_keypair()
        cls.other_priv_pem, _ = generate_ed25519_keypair()

    def test_valid_signed_attestation_verifies_receipt_and_reconciles_to_verified(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            fx = AttestedFixture(root, self.priv_pem, self.pub_pem)
            receipt_ref = fx.write_attested_receipt()
            policy_path = root / "external-policy.json"
            policy_path.write_text(json.dumps(fx.policy_dict()), encoding="utf-8")
            policy = load_trust_policy(policy_path)
            verify_receipt(root, receipt_ref, fx.evidence.row, "source", "app", trust_policy=policy, now_utc=NOW)
            source = dict(fx.evidence.row, source_error=None)
            classification = {
                "id": source["id"],
                "source_revision": "source",
                "source_sha256": source["source_sha256"],
                "milestone": "R3",
                "owner": "desktop",
                "target_module": "crates/head",
                "acceptance_test": "native",
                "state": "verified",
                "issues": ["https://github.com/Oblikovati/Oblikovati/issues/3978"],
                "api_revision": "a" * 40,
                "kernel_revision": "b" * 40,
                "last_receipt": receipt_ref,
            }
            result = reconcile_row(
                source,
                classification,
                "source",
                "app",
                True,
                root,
                lambda r, art, row, rev, app: verify_receipt(r, art, row, rev, app, trust_policy=policy, now_utc=NOW),
                check_receipt_integrity,
            )
            self.assertEqual(result["state"], "verified")
            self.assertFalse(result["stale"])
            self.assertEqual(summarize([result], "area")["application"]["verified"], 1)

    def test_missing_external_policy_or_missing_attestation_stays_stale(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
            attested = fx.write_attested_receipt()
            with self.assertRaisesRegex(StaleEvidence, "build provenance is unproven"):
                verify_receipt(fx.root, attested, fx.evidence.row, "source", "app")
            historical = fx.evidence.receipt()
            with self.assertRaisesRegex(StaleEvidence, "build provenance is unproven"):
                verify_receipt(fx.root, historical, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)

    def test_signature_tampering_and_wrong_key_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
            wrong_key = fx.write_attested_receipt(signing_key=self.other_priv_pem)
            with self.assertRaisesRegex(ValueError, "Ed25519 signature"):
                verify_receipt(fx.root, wrong_key, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)
            tampered_payload = fx.payload(source_tree_sha256="9" * 64)
            tampered = fx.write_attested_receipt(envelope_overrides={"payload": tampered_payload})
            with self.assertRaisesRegex(ValueError, "Ed25519 signature"):
                verify_receipt(fx.root, tampered, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)

    def test_revoked_expired_unknown_key_and_unknown_schema_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
            receipt = fx.write_attested_receipt()
            with self.assertRaisesRegex(ValueError, "revoked"):
                verify_receipt(fx.root, receipt, fx.evidence.row, "source", "app", trust_policy=fx.policy(revoked=True), now_utc=NOW)
            expired_now = datetime(2028, 1, 1, tzinfo=timezone.utc)
            with self.assertRaisesRegex(ValueError, "expired"):
                verify_receipt(fx.root, receipt, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=expired_now)
            bad_schema = fx.write_attested_receipt(envelope_overrides={"schema": "oblikovati-bdd-attestation-v99"})
            with self.assertRaisesRegex(ValueError, "schema"):
                verify_receipt(fx.root, bad_schema, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)
            unknown_key = fx.write_attested_receipt(envelope_overrides={"key_id": "rogue-builder"})
            with self.assertRaisesRegex(ValueError, "approved builder key"):
                verify_receipt(fx.root, unknown_key, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)

    def test_forbidden_compiler_env_and_isolation_flags_are_rejected(self) -> None:
        for env_key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS"):
            with tempfile.TemporaryDirectory() as folder:
                fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
                receipt = fx.write_attested_receipt(payload_overrides={"build_env": {env_key: "--cfg probe_override"}})
                with self.assertRaisesRegex(ValueError, "forbidden compiler"):
                    verify_receipt(fx.root, receipt, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)
        for flag in ("network_isolated", "ignored_files_excluded"):
            with tempfile.TemporaryDirectory() as folder:
                fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
                receipt = fx.write_attested_receipt(payload_overrides={flag: False})
                with self.assertRaisesRegex(ValueError, flag):
                    verify_receipt(fx.root, receipt, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)

    def test_image_lockfile_runner_and_artifact_substitutions_are_rejected(self) -> None:
        cases = [
            ({"build_image_digest": "sha256:" + "9" * 64}, "build_image_digest"),
            ({"runtime_image_digest": "sha256:" + "9" * 64}, "runtime_image_digest"),
            ({"platform": "windows-x86_64"}, "platform"),
            ({"renderer": "Software"}, "renderer"),
            ({"cargo_lock_sha256": "0" * 64}, "cargo_lock_sha256"),
            ({"execution": {"runner_sha256": "0" * 64, "desktop_sha256": "f" * 64}}, "runner_sha256"),
            ({"execution": {"runner_sha256": "e" * 64, "desktop_sha256": "0" * 64}}, "desktop_sha256"),
            ({"capture_sha256s": ["0" * 64]}, "capture_sha256s"),
            ({"cucumber_sha256": "0" * 64}, "cucumber_sha256"),
        ]
        for overrides, pattern in cases:
            with tempfile.TemporaryDirectory() as folder:
                fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
                receipt = fx.write_attested_receipt(payload_overrides=overrides)
                with self.assertRaisesRegex(ValueError, pattern):
                    verify_receipt(fx.root, receipt, fx.evidence.row, "source", "app", trust_policy=fx.policy(), now_utc=NOW)

    def test_malformed_trust_policy_inputs_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
            bad_version = fx.policy_dict()
            bad_version["version"] = 2
            with self.assertRaisesRegex(ValueError, "version"):
                parse_trust_policy(bad_version)
            bad_digest = fx.policy_dict(allowed_build_images=["not-a-digest"])
            with self.assertRaisesRegex(ValueError, "sha256:"):
                parse_trust_policy(bad_digest)
            bad_window = fx.policy_dict(not_before="2027-01-01T00:00:00Z", not_after="2026-01-01T00:00:00Z")
            with self.assertRaisesRegex(ValueError, "not_after"):
                parse_trust_policy(bad_window)
            duplicate = fx.policy_dict()
            builders = list(duplicate["builders"])  # type: ignore[arg-type]
            duplicate["builders"] = builders + builders
            with self.assertRaisesRegex(ValueError, "duplicate key_id"):
                parse_trust_policy(duplicate)

    def test_verify_attestation_envelope_rejects_omitted_fields_and_cargo_config_poisoning(self) -> None:
        omitted_cases = [
            ("cargo_configs", "cargo_configs"),
            ("toolchain", "toolchain"),
            ("clean_env_verified", "clean_env_verified"),
            ("build_image_digest", "build_image_digest"),
            ("runtime_image_digest", "runtime_image_digest"),
            ("runner_sha256", "runner_sha256"),
            ("desktop_sha256", "desktop_sha256"),
        ]
        for field, pattern in omitted_cases:
            with tempfile.TemporaryDirectory() as folder:
                fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
                payload = fx.payload()
                payload.pop(field)
                envelope = sign_attestation(payload, self.priv_pem, "ci-builder-linux-1")
                check = AttestationCheckInput(
                    fx.root, fx.receipt_data, envelope, fx.policy(), fx.evidence.row, "source", "app", NOW
                )
                with self.assertRaisesRegex(ValueError, pattern):
                    verify_attestation_envelope(check)

        for key in ("runner_running_image", "desktop_running_image"):
            with tempfile.TemporaryDirectory() as folder:
                fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
                payload = fx.payload()
                execution = dict(payload["execution"])  # type: ignore[arg-type]
                execution.pop(key)
                payload["execution"] = execution
                envelope = sign_attestation(payload, self.priv_pem, "ci-builder-linux-1")
                check = AttestationCheckInput(
                    fx.root, fx.receipt_data, envelope, fx.policy(), fx.evidence.row, "source", "app", NOW
                )
                with self.assertRaisesRegex(ValueError, key):
                    verify_attestation_envelope(check)

        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            fx = AttestedFixture(root, self.priv_pem, self.pub_pem)
            (root / ".cargo").mkdir()
            (root / ".cargo" / "config.toml").write_text(
                '[build]\nrustc-wrapper = "sccache"\n', encoding="utf-8"
            )
            envelope = sign_attestation(fx.payload(), self.priv_pem, "ci-builder-linux-1")
            check = AttestationCheckInput(
                fx.root, fx.receipt_data, envelope, fx.policy(), fx.evidence.row, "source", "app", NOW
            )
            with self.assertRaisesRegex(ValueError, "rustc-wrapper"):
                verify_attestation_envelope(check)

    def test_verify_attestation_envelope_checks_attested_build_cargo_configs_not_verifier_host(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            outer = Path(folder)
            # Poison the VERIFIER host's ancestor .cargo/config.toml to prove verification
            # inspects the attested build payload rather than the verifier host's ancestor disk.
            (outer / ".cargo").mkdir()
            (outer / ".cargo" / "config.toml").write_text(
                '[build]\nrustc-wrapper = "/verifier-host-only"\n', encoding="utf-8"
            )
            root = outer / "workspace"
            root.mkdir()
            fx = AttestedFixture(root, self.priv_pem, self.pub_pem)
            clean_toml = '[net]\noffline = true\n'
            clean_sha = hashlib.sha256(clean_toml.encode("utf-8")).hexdigest()
            (root / ".cargo").mkdir()
            (root / ".cargo" / "config.toml").write_text(clean_toml, encoding="utf-8")

            # Missing committed workspace config from attested cargo_configs is rejected.
            missing_env = sign_attestation(fx.payload(cargo_configs=[]), self.priv_pem, "ci-builder-linux-1")
            with self.assertRaisesRegex(ValueError, "not attested"):
                verify_attestation_envelope(
                    AttestationCheckInput(
                        fx.root, fx.receipt_data, missing_env, fx.policy(), fx.evidence.row, "source", "app", NOW
                    )
                )

            # Matching clean attested workspace config passes despite verifier host ancestor config.
            clean_entry = {"path": "/builder/repo/.cargo/config.toml", "scope": "workspace", "sha256": clean_sha, "content": clean_toml}
            good_env = sign_attestation(fx.payload(cargo_configs=[clean_entry]), self.priv_pem, "ci-builder-linux-1")
            verify_attestation_envelope(
                AttestationCheckInput(
                    fx.root, fx.receipt_data, good_env, fx.policy(), fx.evidence.row, "source", "app", NOW
                )
            )

            # Poisoned builder-side CARGO_HOME config carried in the attestation is rejected.
            poison_toml = '[build]\nrustc-wrapper = "sccache"\n'
            poison_entry = {
                "path": "/builder/.cargo/config.toml",
                "scope": "cargo_home",
                "sha256": hashlib.sha256(poison_toml.encode("utf-8")).hexdigest(),
                "content": poison_toml,
            }
            poison_env = sign_attestation(
                fx.payload(cargo_configs=[clean_entry, poison_entry]), self.priv_pem, "ci-builder-linux-1"
            )
            with self.assertRaisesRegex(ValueError, "rustc-wrapper"):
                verify_attestation_envelope(
                    AttestationCheckInput(
                        fx.root, fx.receipt_data, poison_env, fx.policy(), fx.evidence.row, "source", "app", NOW
                    )
                )

            # Opaque remote cargo_home entry without content fails closed.
            opaque_entry = {
                "path": "/builder/.cargo/config.toml",
                "scope": "cargo_home",
                "sha256": clean_sha,
            }
            opaque_env = sign_attestation(
                fx.payload(cargo_configs=[clean_entry, opaque_entry]), self.priv_pem, "ci-builder-linux-1"
            )
            with self.assertRaisesRegex(ValueError, "missing verifiable Cargo config content"):
                verify_attestation_envelope(
                    AttestationCheckInput(
                        fx.root, fx.receipt_data, opaque_env, fx.policy(), fx.evidence.row, "source", "app", NOW
                    )
                )

    def _assert_bad_running_image_pid_rejected(self, image_key: str, bad_pid: object, omit: bool = False) -> None:
        with tempfile.TemporaryDirectory() as folder:
            fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
            payload = fx.payload()
            execution = copy.deepcopy(payload["execution"])
            assert isinstance(execution, dict)
            record = execution[image_key]
            assert isinstance(record, dict)
            if omit:
                record.pop("pid", None)
            else:
                record["pid"] = bad_pid
            payload["execution"] = execution
            envelope = sign_attestation(payload, self.priv_pem, "ci-builder-linux-1")
            check = AttestationCheckInput(
                fx.root, fx.receipt_data, envelope, fx.policy(), fx.evidence.row, "source", "app", NOW
            )
            with self.assertRaisesRegex(ValueError, rf"execution\.{image_key}\.pid.*expected positive integer PID"):
                verify_attestation_envelope(check)

    def test_running_image_requires_positive_integer_pid_and_rejects_static_fallback(self) -> None:
        for image_key in ("runner_running_image", "desktop_running_image"):
            self._assert_bad_running_image_pid_rejected(image_key, None, omit=True)
            for bad_pid in (None, 0, -5, True, False, "1234"):
                self._assert_bad_running_image_pid_rejected(image_key, bad_pid)
        with tempfile.TemporaryDirectory() as folder:
            fx = AttestedFixture(Path(folder), self.priv_pem, self.pub_pem)
            envelope = sign_attestation(fx.payload(), self.priv_pem, "ci-builder-linux-1")
            verify_attestation_envelope(
                AttestationCheckInput(
                    fx.root, fx.receipt_data, envelope, fx.policy(), fx.evidence.row, "source", "app", NOW
                )
            )


if __name__ == "__main__":
    unittest.main()
