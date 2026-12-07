// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive fail-closed crate rules for M50 Strangler-Fig migration.

pub(crate) const VALID_SURFACES: &[&str] = &[
    "command_descriptor",
    "bindable_operations",
    "command_bar_grammar",
    "ui_panel_spec",
    "start_tool",
    "wire_handler",
    "codec",
    "evaluate",
];

#[derive(Debug, Clone, Copy)]
pub(crate) struct CrateRule {
    pub(crate) normal_deps: &'static [&'static str],
    pub(crate) dev_deps: &'static [&'static str],
    pub(crate) build_deps: &'static [&'static str],
    pub(crate) allows_martensite: bool,
    pub(crate) is_bounded_context: bool,
    pub(crate) is_cad_bounded_context: bool,
    pub(crate) transitional_strangler: bool,
    pub(crate) allows_legacy_bridge: bool,
    pub(crate) forbids_imgui: bool,
    pub(crate) max_facade_items: usize,
    pub(crate) max_path_escapes: usize,
}

impl CrateRule {
    pub(crate) const fn enforces_bc_strict(&self) -> bool {
        self.is_bounded_context && !self.transitional_strangler
    }

    pub(crate) const fn enforces_cad_precision(&self) -> bool {
        self.is_cad_bounded_context && !self.transitional_strangler
    }

    const fn with_legacy_bridge(mut self) -> Self {
        self.allows_legacy_bridge = true;
        self
    }
}

/// Only legacy horizontal strangler crates may import `::legacy` from a BC bridge until T10.
pub(crate) fn allows_consuming_legacy_bridge(crate_name: &str) -> bool {
    matches!(
        crate_name,
        "oblikovati-model" | "oblikovati-martensite" | "oblikovati-persistence"
    )
}

const fn bc_rule(
    normal_deps: &'static [&'static str],
    allows_martensite: bool,
    is_cad_bounded_context: bool,
    max_facade_items: usize,
) -> CrateRule {
    CrateRule {
        normal_deps,
        dev_deps: &[],
        build_deps: &[],
        allows_martensite,
        is_bounded_context: true,
        is_cad_bounded_context,
        transitional_strangler: false,
        allows_legacy_bridge: false,
        forbids_imgui: true,
        max_facade_items,
        max_path_escapes: 0,
    }
}

const fn host_rule(
    normal_deps: &'static [&'static str],
    dev_deps: &'static [&'static str],
    allows_martensite: bool,
    forbids_imgui: bool,
    max_path_escapes: usize,
) -> CrateRule {
    CrateRule {
        normal_deps,
        dev_deps,
        build_deps: &[],
        allows_martensite,
        is_bounded_context: false,
        is_cad_bounded_context: false,
        transitional_strangler: false,
        allows_legacy_bridge: false,
        forbids_imgui,
        max_facade_items: 0,
        max_path_escapes,
    }
}

const CRATE_RULES: &[(&str, CrateRule)] = &[
    // --- Target M50 Bounded Contexts (strict from day 1, zero path escapes) ---
    (
        "oblikovati-foundation",
        bc_rule(&["oblikovati-api", "oblikovati-solve"], false, false, 120),
    ),
    (
        "oblikovati-storage",
        bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
            50,
        ),
    ),
    (
        "oblikovati-command-core",
        bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
            110,
        ),
    ),
    (
        "oblikovati-parameters",
        bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-command-core",
            ],
            false,
            false,
            30,
        ),
    ),
    (
        "oblikovati-assets",
        bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-command-core",
            ],
            false,
            false,
            30,
        ),
    ),
    // Strict CAD Bounded Contexts with narrow legacy bridges until T10 (#4273).
    (
        "oblikovati-sketch",
        bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-solve",
            ],
            true,
            true,
            35,
        )
        .with_legacy_bridge(),
    ),
    (
        "oblikovati-part",
        bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
            ],
            true,
            true,
            40,
        )
        .with_legacy_bridge(),
    ),
    (
        "oblikovati-assembly",
        bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
                "oblikovati-part",
            ],
            true,
            true,
            30,
        )
        .with_legacy_bridge(),
    ),
    // Strict Drawing CAD Bounded Context (retired transitional strangler in T08 / #4271).
    (
        "oblikovati-drawing",
        bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
            ],
            true,
            true,
            30,
        )
        .with_legacy_bridge(),
    ),
    (
        "oblikovati-workspace",
        bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
                "oblikovati-drawing",
            ],
            false,
            false,
            40,
        ),
    ),
    // --- Tier-3 Black-Box BDD Runner (#4274 / T11): zero white-box crate deps ---
    ("oblikovati-bdd", host_rule(&["oblikovati-api"], &[], false, true, 0)),
    // Frozen legacy white-box BDD strangler pending migration & deletion (#4298).
    ("oblikovati-bdd-legacy", host_rule(&[], LEGACY_BDD_DEV_DEPS, false, false, 0)),
    // --- Existing non-legacy crates (strangler ratchets shrink per PR T02-T12) ---
    ("oblikovati-solve", host_rule(&[], &[], false, true, 0)),
    ("oblikovati-script", host_rule(&["oblikovati-api", "oblikovati-foundation"], &[], false, true, 0)),
    ("oblikovati-build", host_rule(&["oblikovati-script"], &[], false, true, 29)),
    // Legacy martensite/model/solve retired in T10; CAD domain crates forbidden.
    (
        "oblikovati-viewport",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-martensite",
                "oblikovati-model",
                "oblikovati-solve",
            ],
            &[],
            true,
            true,
            0,
        ),
    ),
    // Legacy model retired in T10; domain crates forbidden in normal + dev.
    (
        "oblikovati-gui",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-command-core",
                "oblikovati-viewport",
                "oblikovati-model",
            ],
            &[],
            false,
            false,
            0,
        ),
    ),
    // sketch/part/assembly/storage forbidden directly; legacy crates retired in T10-T12.
    (
        "oblikovati-head",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-command-core",
                "oblikovati-workspace",
                "oblikovati-gui",
                "oblikovati-viewport",
                "oblikovati-addin-host",
                "oblikovati-script",
                "oblikovati-cli",
                "oblikovati-drawing",
                "oblikovati-martensite",
                "oblikovati-model",
                "oblikovati-persistence",
                "oblikovati-session",
                "oblikovati-automation",
            ],
            &["oblikovati-solve"],
            false,
            false,
            0,
        ),
    ),
    (
        "oblikovati-cli",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-workspace",
                "oblikovati-script",
            ],
            &[
                "oblikovati-assembly",
                "oblikovati-assets",
                "oblikovati-drawing",
                "oblikovati-parameters",
                "oblikovati-part",
                "oblikovati-sketch",
            ],
            false,
            true,
            0,
        ),
    ),
    (
        "oblikovati-addin-host",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-workspace",
            ],
            &["oblikovati-storage"],
            false,
            true,
            0,
        ),
    ),
    (
        "oblikovati-web",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-command-core",
                "oblikovati-workspace",
                "oblikovati-viewport",
                "oblikovati-head",
                "oblikovati-automation",
                "oblikovati-drawing",
                "oblikovati-martensite",
                "oblikovati-model",
                "oblikovati-persistence",
                "oblikovati-session",
            ],
            &[],
            false,
            true,
            0,
        ),
    ),
    // --- Legacy Strangler Crates (deleted only in T12 after full git-mv migration) ---
    (
        "oblikovati-model",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-solve",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
                "oblikovati-drawing",
                "oblikovati-command-core",
            ],
            &[],
            false,
            true,
            0,
        ),
    ),
    (
        "oblikovati-persistence",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-model",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-parameters",
                "oblikovati-assets",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
                "oblikovati-drawing",
                "oblikovati-workspace",
            ],
            &[],
            false,
            true,
            0,
        ),
    ),
    (
        "oblikovati-martensite",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-model",
                "oblikovati-solve",
                "oblikovati-foundation",
                "oblikovati-sketch",
                "oblikovati-part",
            ],
            &["oblikovati-persistence", "oblikovati-session"],
            true,
            true,
            0,
        ),
    ),
    (
        "oblikovati-session",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-martensite",
                "oblikovati-model",
                "oblikovati-persistence",
                "oblikovati-solve",
                "oblikovati-foundation",
                "oblikovati-command-core",
            ],
            &[],
            false,
            true,
            0,
        ),
    ),
    (
        "oblikovati-automation",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-martensite",
                "oblikovati-model",
                "oblikovati-persistence",
                "oblikovati-session",
                "oblikovati-solve",
                "oblikovati-foundation",
                "oblikovati-command-core",
                "oblikovati-parameters",
                "oblikovati-assets",
                "oblikovati-assembly",
                "oblikovati-drawing",
                "oblikovati-workspace",
            ],
            &[],
            false,
            true,
            0,
        ),
    ),
];

const LEGACY_BDD_DEV_DEPS: &[&str] = &[
    "oblikovati-api", "oblikovati-automation", "oblikovati-drawing", "oblikovati-gui",
    "oblikovati-head", "oblikovati-martensite", "oblikovati-model", "oblikovati-persistence",
    "oblikovati-session", "oblikovati-solve", "oblikovati-viewport",
];

/// Fail-closed rule lookup covering every existing and target M50 workspace crate.
pub(crate) fn crate_rule(name: &str) -> Option<CrateRule> {
    CRATE_RULES
        .iter()
        .find(|(crate_name, _)| *crate_name == name)
        .map(|(_, rule)| *rule)
}
