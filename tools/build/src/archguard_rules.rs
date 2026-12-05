// SPDX-License-Identifier: GPL-2.0-only
//! Static M50 Bounded-Context architectural rules and allowlist parsing (ADR-0045..0048).

use crate::process::BuildResult;
use serde::Deserialize;

/// Allowed direct `martensite-*` Shared Kernel importers (ADR-0047).
/// `oblikovati-martensite` is a temporary legacy ratchet removed in T09/T12.
pub(crate) const MARTENSITE_IMPORTERS: &[&str] = &[
    "oblikovati-sketch",
    "oblikovati-part",
    "oblikovati-assembly",
    "oblikovati-drawing",
    "oblikovati-viewport",
    "oblikovati-martensite",
];

/// Headless crates that must never depend on or import GUI/ImGui crates.
pub(crate) const NO_GUI_CRATES: &[&str] = &[
    "oblikovati-foundation",
    "oblikovati-storage",
    "oblikovati-command-core",
    "oblikovati-parameters",
    "oblikovati-assets",
    "oblikovati-sketch",
    "oblikovati-part",
    "oblikovati-assembly",
    "oblikovati-drawing",
    "oblikovati-workspace",
    "oblikovati-bdd",
];

/// Presentation crates that must never depend on or import `martensite-*` modeling crates.
pub(crate) const NO_MARTENSITE_CRATES: &[&str] = &["oblikovati-gui", "oblikovati-head"];

/// Temporary M50 legacy ratchet for `#[path = "...tests/"]` directives in `src/`.
/// Every new Bounded-Context crate has a hard limit of 0; legacy ratchets shrink
/// as T09/T11 delete them and are removed completely in T12.
pub(crate) fn legacy_path_tests_limit(package_name: &str) -> usize {
    match package_name {
        "oblikovati-addin-host" => 1,
        "oblikovati-automation" => 8,
        "oblikovati-gui" => 67,
        "oblikovati-head" => 55,
        "oblikovati-martensite" => 27,
        "oblikovati-model" => 20,
        "oblikovati-persistence" => 1,
        "oblikovati-session" => 1,
        "oblikovati-viewport" => 25,
        "oblikovati-build" => 29,
        _ => 0,
    }
}

/// Allowed internal `oblikovati-*` workspace dependencies per Bounded-Context crate (ADR-0045).
/// Returns `None` for legacy horizontal crates being retired in T09.
pub(crate) fn allowed_internal_deps(package_name: &str) -> Option<&'static [&'static str]> {
    match package_name {
        "oblikovati-foundation" => Some(&["oblikovati-api", "oblikovati-solve"]),
        "oblikovati-storage" => Some(&["oblikovati-api", "oblikovati-foundation"]),
        "oblikovati-command-core" => Some(&["oblikovati-api", "oblikovati-foundation"]),
        "oblikovati-parameters" => Some(&[
            "oblikovati-api",
            "oblikovati-foundation",
            "oblikovati-storage",
            "oblikovati-command-core",
        ]),
        "oblikovati-assets" => Some(&[
            "oblikovati-api",
            "oblikovati-foundation",
            "oblikovati-storage",
            "oblikovati-command-core",
        ]),
        "oblikovati-sketch" => Some(&[
            "oblikovati-api",
            "oblikovati-foundation",
            "oblikovati-storage",
            "oblikovati-command-core",
            "oblikovati-parameters",
        ]),
        "oblikovati-part" => Some(&[
            "oblikovati-api",
            "oblikovati-foundation",
            "oblikovati-storage",
            "oblikovati-command-core",
            "oblikovati-parameters",
            "oblikovati-assets",
            "oblikovati-sketch",
        ]),
        "oblikovati-assembly" => Some(&[
            "oblikovati-api",
            "oblikovati-foundation",
            "oblikovati-storage",
            "oblikovati-command-core",
            "oblikovati-parameters",
            "oblikovati-assets",
            "oblikovati-part",
        ]),
        "oblikovati-drawing" => Some(&[
            "oblikovati-api",
            "oblikovati-foundation",
            "oblikovati-storage",
            "oblikovati-command-core",
            "oblikovati-parameters",
            "oblikovati-assets",
            "oblikovati-sketch",
            "oblikovati-part",
            "oblikovati-assembly",
            // Temporary legacy ratchet until T08 migrates crates/drawing.
            "oblikovati-model",
            "oblikovati-persistence",
            "oblikovati-martensite",
            "oblikovati-automation",
        ]),
        "oblikovati-workspace" => Some(&[
            "oblikovati-api",
            "oblikovati-foundation",
            "oblikovati-storage",
            "oblikovati-command-core",
            "oblikovati-parameters",
            "oblikovati-assets",
            "oblikovati-sketch",
            "oblikovati-part",
            "oblikovati-assembly",
            "oblikovati-drawing",
        ]),
        "oblikovati-bdd" => Some(&["oblikovati-api"]),
        _ => None,
    }
}

/// Maximum number of top-level `pub` items allowed in a Bounded-Context `lib.rs` facade.
pub(crate) fn facade_pub_ceiling(package_name: &str) -> Option<usize> {
    match package_name {
        "oblikovati-foundation"
        | "oblikovati-command-core"
        | "oblikovati-sketch"
        | "oblikovati-part"
        | "oblikovati-workspace" => Some(35),
        "oblikovati-storage"
        | "oblikovati-parameters"
        | "oblikovati-assets"
        | "oblikovati-assembly"
        | "oblikovati-drawing" => Some(30),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct AllowedNotApplicable {
    pub(crate) slice: String,
    pub(crate) surface: String,
    pub(crate) reason: String,
}

#[derive(Debug, Deserialize)]
struct AllowedNotApplicableFile {
    #[serde(default)]
    allow: Vec<AllowedNotApplicable>,
}

const FORBIDDEN_REASON_FRAGMENTS: &[&str] = &[
    "todo",
    "tbd",
    "wip",
    "fixme",
    "not implemented",
    "placeholder",
    "stub",
];

/// Parse and validate `architecture/allowed-not-applicable.toml`, rejecting empty or
/// placeholder reasons so `Surface::NotApplicable` cannot bypass vertical-slice gates.
pub(crate) fn parse_allowed_not_applicable(text: &str) -> BuildResult<Vec<AllowedNotApplicable>> {
    let parsed: AllowedNotApplicableFile = toml::from_str(text)
        .map_err(|error| format!("architecture/allowed-not-applicable.toml: {error}"))?;
    for entry in &parsed.allow {
        validate_not_applicable_entry(entry)?;
    }
    Ok(parsed.allow)
}

fn validate_not_applicable_entry(entry: &AllowedNotApplicable) -> BuildResult<()> {
    if entry.slice.trim().is_empty() || entry.surface.trim().is_empty() {
        return Err(format!(
            "allowed-not-applicable entry {entry:?}: expected non-empty slice and surface"
        ));
    }
    validate_not_applicable_reason(&entry.reason, &format!("{}:{}", entry.slice, entry.surface))
}

pub(crate) fn validate_not_applicable_reason(reason: &str, context: &str) -> BuildResult<()> {
    let normalized = reason.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return Err(format!(
            "{context}: Surface::NotApplicable reason is empty; expected a domain rationale"
        ));
    }
    if let Some(bad) = FORBIDDEN_REASON_FRAGMENTS
        .iter()
        .find(|fragment| normalized.contains(**fragment))
    {
        return Err(format!(
            "{context}: Surface::NotApplicable reason {reason:?} contains forbidden placeholder {bad:?}"
        ));
    }
    Ok(())
}
