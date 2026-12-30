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
    pub(crate) forbids_imgui: bool,
    pub(crate) max_facade_items: usize,
}

impl CrateRule {
    pub(crate) const fn enforces_bc_strict(&self) -> bool {
        self.is_bounded_context
    }

    pub(crate) const fn enforces_cad_precision(&self) -> bool {
        self.is_cad_bounded_context
    }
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
        forbids_imgui: true,
        max_facade_items,
    }
}

pub(crate) const fn host_rule(
    normal_deps: &'static [&'static str],
    dev_deps: &'static [&'static str],
    allows_martensite: bool,
    forbids_imgui: bool,
) -> CrateRule {
    CrateRule {
        normal_deps,
        dev_deps,
        build_deps: &[],
        allows_martensite,
        is_bounded_context: false,
        is_cad_bounded_context: false,
        forbids_imgui,
        max_facade_items: 0,
    }
}

/// The steps of one area use the driver, and never the steps of another area (#4429).
const BDD_AREA: CrateRule = host_rule(&["oblikovati-api", "oblikovati-bdd-core"], &[], false, true);

const CRATE_RULES: &[(&str, CrateRule)] = &[
    // --- Target M50 Bounded Contexts (strict from day 1, zero path escapes) ---
    (
        "oblikovati-foundation",
        bc_rule(&["oblikovati-api", "oblikovati-solve"], false, false, 121),
    ),
    (
        "oblikovati-storage",
        bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
            42,
        ),
    ),
    (
        "oblikovati-updater",
        bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
            41,
        ),
    ),
    (
        "oblikovati-thumbnailer",
        host_rule(
            &["oblikovati-foundation", "oblikovati-storage"],
            &[],
            false,
            true,
        ),
    ),
    (
        "oblikovati-command-core",
        bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
            102,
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
            24,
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
            18,
        ),
    ),
    // Strict CAD Bounded Contexts (all legacy bridges retired in #4308).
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
        ),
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
            28,
        ),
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
                "oblikovati-solve",
            ],
            true,
            true,
            30,
        ),
    ),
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
            18,
        ),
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
    (
        "oblikovati-bdd",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-bdd-core",
                "oblikovati-bdd-application",
                "oblikovati-bdd-assembly",
                "oblikovati-bdd-drawing",
                "oblikovati-bdd-part",
                "oblikovati-bdd-sketch",
                "oblikovati-bdd-sketch3d",
                "oblikovati-bdd-surface",
            ],
            &[],
            false,
            true,
        ),
    ),
    (
        "oblikovati-bdd-core",
        host_rule(&["oblikovati-api"], &[], false, true),
    ),
    ("oblikovati-bdd-application", BDD_AREA),
    ("oblikovati-bdd-assembly", BDD_AREA),
    ("oblikovati-bdd-drawing", BDD_AREA),
    ("oblikovati-bdd-part", BDD_AREA),
    ("oblikovati-bdd-sketch", BDD_AREA),
    ("oblikovati-bdd-sketch3d", BDD_AREA),
    ("oblikovati-bdd-surface", BDD_AREA),
    // --- Existing non-legacy crates (strangler ratchets shrink per PR T02-T12) ---
    ("oblikovati-solve", host_rule(&[], &[], false, true)),
    (
        "oblikovati-script",
        host_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            &[],
            false,
            true,
        ),
    ),
    (
        "oblikovati-build",
        host_rule(&["oblikovati-script"], &[], false, true),
    ),
    // Pure rendering viewport: zero legacy crate deps and zero CAD domain deps (#4308).
    (
        "oblikovati-viewport",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-command-core",
            ],
            &[],
            true,
            true,
        ),
    ),
    // Pure GUI presentation shell: zero legacy crate deps and zero CAD domain deps (#4308).
    (
        "oblikovati-gui",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-command-core",
                "oblikovati-viewport",
            ],
            &[],
            false,
            false,
        ),
    ),
    // Pure desktop composition root: zero CAD domain or retired legacy crate dependencies (#4308).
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
            ],
            &[],
            false,
            false,
        ),
    ),
    (
        "oblikovati-cli",
        host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-storage",
                "oblikovati-updater",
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
            ],
            &[],
            false,
            true,
        ),
    ),
];

/// Fail-closed rule lookup covering every workspace crate.
pub(crate) fn crate_rule(name: &str) -> Option<CrateRule> {
    CRATE_RULES
        .iter()
        .find(|(crate_name, _)| *crate_name == name)
        .map(|(_, rule)| *rule)
}
