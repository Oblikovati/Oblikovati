# SPDX-License-Identifier: GPL-2.0-only
"""External builder trust policy for native BDD build provenance (#3978)."""

from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
import json
import re
from typing import Mapping

POLICY_VERSION = 1
ATTESTATION_SCHEMA_V1 = "oblikovati-bdd-attestation-v1"
_SHA256_PREFIX_RE = re.compile(r"^sha256:[0-9a-f]{64}$")
_POLICY_KEYS = frozenset({"version", "attestation_schema", "builders"})
_BUILDER_KEYS = frozenset({
    "key_id",
    "public_key_pem",
    "revoked",
    "not_before",
    "not_after",
    "allowed_platforms",
    "allowed_build_images",
    "allowed_runtime_images",
    "allowed_renderers",
})


@dataclass(frozen=True)
class BuilderAuthority:
    """One approved external builder signing key and its allowed immutable images."""

    key_id: str
    public_key_pem: str
    revoked: bool
    not_before: datetime
    not_after: datetime
    allowed_platforms: tuple[str, ...]
    allowed_build_images: tuple[str, ...]
    allowed_runtime_images: tuple[str, ...]
    allowed_renderers: tuple[str, ...]


@dataclass(frozen=True)
class TrustPolicy:
    """External verifier trust policy loaded outside any receipt (#3978)."""

    version: int
    attestation_schema: str
    builders: Mapping[str, BuilderAuthority]


def parse_utc_timestamp(value: object, label: str) -> datetime:
    """Parse an ISO-8601 UTC timestamp; example: parse_utc_timestamp('2026-01-01T00:00:00Z', 'issued_at')."""
    if not isinstance(value, str) or not value.endswith("Z"):
        raise ValueError(f"{label} {value!r}: expected an ISO-8601 UTC string ending in 'Z'")
    try:
        parsed = datetime.fromisoformat(value[:-1] + "+00:00")
    except ValueError as error:
        raise ValueError(f"{label} {value!r}: expected valid ISO-8601 UTC timestamp") from error
    return parsed.astimezone(timezone.utc)


def require_nonempty_str(mapping: Mapping[str, object], key: str, label: str) -> str:
    """Require a nonempty string field; example: require_nonempty_str(obj, 'key_id', 'builder')."""
    value = mapping.get(key)
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"{label}.{key} {value!r}: expected a nonempty string")
    return value


def require_string_tuple(mapping: Mapping[str, object], key: str, label: str) -> tuple[str, ...]:
    """Require a nonempty list of nonempty strings; example: require_string_tuple(obj, 'allowed_platforms', 'b')."""
    raw = mapping.get(key)
    if not isinstance(raw, list) or not raw or not all(isinstance(v, str) and v.strip() for v in raw):
        raise ValueError(f"{label}.{key} {raw!r}: expected a nonempty list of nonempty strings")
    return tuple(raw)


def require_image_digests(mapping: Mapping[str, object], key: str, label: str) -> tuple[str, ...]:
    """Require immutable sha256 image digests; example: require_image_digests(obj, 'allowed_build_images', 'b')."""
    values = require_string_tuple(mapping, key, label)
    for digest in values:
        if not _SHA256_PREFIX_RE.fullmatch(digest):
            raise ValueError(f"{label}.{key} {digest!r}: expected 'sha256:<64 lowercase hex>'")
    return values


def _parse_builder_validity(
    raw: Mapping[str, object], key_id: str
) -> tuple[str, bool, datetime, datetime]:
    pem = require_nonempty_str(raw, "public_key_pem", f"builder {key_id!r}")
    if "BEGIN PUBLIC KEY" not in pem or "END PUBLIC KEY" not in pem:
        raise ValueError(f"builder {key_id!r} public_key_pem: expected PEM-encoded Ed25519 public key")
    revoked = raw["revoked"]
    if not isinstance(revoked, bool):
        raise ValueError(f"builder {key_id!r} revoked {revoked!r}: expected boolean")
    not_before = parse_utc_timestamp(raw["not_before"], f"builder {key_id!r} not_before")
    not_after = parse_utc_timestamp(raw["not_after"], f"builder {key_id!r} not_after")
    if not_after <= not_before:
        raise ValueError(f"builder {key_id!r} validity: expected not_after > not_before")
    return pem, revoked, not_before, not_after


def _parse_builder(raw: object) -> BuilderAuthority:
    if not isinstance(raw, dict) or set(raw) != _BUILDER_KEYS:
        raise ValueError(f"trust policy builder {raw!r}: expected keys {sorted(_BUILDER_KEYS)}")
    key_id = require_nonempty_str(raw, "key_id", "builder")
    pem, revoked, not_before, not_after = _parse_builder_validity(raw, key_id)
    label = f"builder {key_id!r}"
    return BuilderAuthority(
        key_id=key_id,
        public_key_pem=pem,
        revoked=revoked,
        not_before=not_before,
        not_after=not_after,
        allowed_platforms=require_string_tuple(raw, "allowed_platforms", label),
        allowed_build_images=require_image_digests(raw, "allowed_build_images", label),
        allowed_runtime_images=require_image_digests(raw, "allowed_runtime_images", label),
        allowed_renderers=require_string_tuple(raw, "allowed_renderers", label),
    )


def parse_trust_policy(raw_policy: object) -> TrustPolicy:
    """Validate an external trust policy object; example: parse_trust_policy(json.loads(text))."""
    if not isinstance(raw_policy, dict) or set(raw_policy) != _POLICY_KEYS:
        raise ValueError(f"trust policy {raw_policy!r}: expected object with keys {sorted(_POLICY_KEYS)}")
    version = raw_policy["version"]
    if type(version) is not int or version != POLICY_VERSION:
        raise ValueError(f"trust policy version {version!r}: expected {POLICY_VERSION}")
    schema = require_nonempty_str(raw_policy, "attestation_schema", "trust policy")
    if schema != ATTESTATION_SCHEMA_V1:
        raise ValueError(f"trust policy schema {schema!r}: expected {ATTESTATION_SCHEMA_V1!r}")
    builders = _parse_policy_builders(raw_policy["builders"])
    return TrustPolicy(version=version, attestation_schema=schema, builders=builders)


def _parse_policy_builders(raw_builders: object) -> dict[str, BuilderAuthority]:
    if not isinstance(raw_builders, list) or not raw_builders:
        raise ValueError(f"trust policy builders {raw_builders!r}: expected a nonempty list")
    builders: dict[str, BuilderAuthority] = {}
    for entry in raw_builders:
        authority = _parse_builder(entry)
        if authority.key_id in builders:
            raise ValueError(f"trust policy builder {authority.key_id!r}: duplicate key_id")
        builders[authority.key_id] = authority
    return builders


def load_trust_policy(path: Path) -> TrustPolicy:
    """Load and validate an external trust policy JSON file; example: load_trust_policy(Path('policy.json'))."""
    raw = json.loads(path.read_text(encoding="utf-8"))
    return parse_trust_policy(raw)
