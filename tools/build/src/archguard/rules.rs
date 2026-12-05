// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive fail-closed crate rules for M50 Strangler-Fig migration.

pub(crate) const MAX_FACADE_ITEMS: usize = 40;
pub(crate) const VALID_SURFACES: &[&str] = &[
    "ribbon",
    "command_bar",
    "shortcut",
    "context_menu",
    "scripting",
    "api_wire",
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
    pub(crate) max_path_escapes: usize,
}

const fn bc_rule(
    normal_deps: &'static [&'static str],
    allows_martensite: bool,
    is_cad_bounded_context: bool,
) -> CrateRule {
    CrateRule {
        normal_deps,
        dev_deps: &[],
        build_deps: &[],
        allows_martensite,
        is_bounded_context: true,
        is_cad_bounded_context,
        forbids_imgui: true,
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
        forbids_imgui,
        max_path_escapes,
    }
}

/// Fail-closed rule table covering every existing and target M50 workspace crate.
/// Unknown workspace crates return `None` and fail `archguard`.
pub(crate) fn crate_rule(name: &str) -> Option<CrateRule> {
    match name {
        // --- Target M50 Bounded Contexts (strict from day 1, zero path escapes) ---
        "oblikovati-foundation" => Some(bc_rule(&["oblikovati-api"], false, false)),
        "oblikovati-assets" => Some(bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
        )),
        "oblikovati-parameters" => Some(bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
        )),
        "oblikovati-command-core" => Some(bc_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            false,
            false,
        )),
        "oblikovati-sketch" => Some(bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-solve",
            ],
            true,
            true,
        )),
        "oblikovati-part" => Some(bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
            ],
            true,
            true,
        )),
        "oblikovati-assembly" => Some(bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
                "oblikovati-part",
            ],
            true,
            true,
        )),
        "oblikovati-exchange" => Some(bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
                "oblikovati-drawing",
            ],
            true,
            false,
        )),
        "oblikovati-workspace" => Some(bc_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
                "oblikovati-drawing",
                "oblikovati-exchange",
            ],
            false,
            false,
        )),

        // --- Existing non-legacy crates (strangler ratchets shrink per PR T02-T12) ---
        "oblikovati-solve" => Some(host_rule(&[], &[], false, true, 0)),
        "oblikovati-script" => Some(host_rule(
            &["oblikovati-api", "oblikovati-foundation"],
            &[],
            false,
            true,
            0,
        )),
        "oblikovati-build" => Some(host_rule(&["oblikovati-script"], &[], false, true, 29)),
        // Legacy martensite/model/solve retired in T10; CAD domain crates forbidden.
        "oblikovati-viewport" => Some(host_rule(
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
            26,
        )),
        // Legacy model retired in T10; assets/sketch/part/assembly/drawing/workspace forbidden.
        "oblikovati-gui" => Some(host_rule(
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
            70,
        )),
        // sketch/part/assembly/exchange forbidden directly; legacy crates retired in T10-T12.
        "oblikovati-head" => Some(host_rule(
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
            55,
        )),
        // Legacy automation/martensite/model/persistence retired in T08.
        "oblikovati-drawing" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
                "oblikovati-automation",
                "oblikovati-martensite",
                "oblikovati-model",
                "oblikovati-persistence",
            ],
            &[],
            true,
            true,
            0,
        )),
        "oblikovati-cli" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-workspace",
                "oblikovati-script",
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
            1,
        )),
        "oblikovati-addin-host" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-workspace",
                "oblikovati-automation",
            ],
            &[
                "oblikovati-model",
                "oblikovati-persistence",
                "oblikovati-session",
            ],
            false,
            true,
            1,
        )),
        "oblikovati-web" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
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
        )),
        "oblikovati-bdd" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
                "oblikovati-sketch",
                "oblikovati-part",
                "oblikovati-assembly",
                "oblikovati-drawing",
                "oblikovati-exchange",
                "oblikovati-workspace",
                "oblikovati-viewport",
                "oblikovati-gui",
                "oblikovati-head",
                "oblikovati-cli",
                "oblikovati-script",
                "oblikovati-addin-host",
                "oblikovati-solve",
                "oblikovati-model",
                "oblikovati-persistence",
                "oblikovati-martensite",
                "oblikovati-session",
                "oblikovati-automation",
            ],
            &[],
            false,
            true,
            0,
        )),

        // --- Legacy Strangler Crates (deleted only in T12 after full git-mv migration) ---
        "oblikovati-model" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-solve",
                "oblikovati-foundation",
                "oblikovati-assets",
                "oblikovati-parameters",
                "oblikovati-command-core",
            ],
            &[],
            false,
            true,
            21,
        )),
        "oblikovati-persistence" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-model",
                "oblikovati-foundation",
            ],
            &[],
            false,
            true,
            1,
        )),
        "oblikovati-martensite" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-model",
                "oblikovati-solve",
                "oblikovati-foundation",
            ],
            &["oblikovati-persistence", "oblikovati-session"],
            true,
            true,
            26,
        )),
        "oblikovati-session" => Some(host_rule(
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
            2,
        )),
        "oblikovati-automation" => Some(host_rule(
            &[
                "oblikovati-api",
                "oblikovati-martensite",
                "oblikovati-model",
                "oblikovati-persistence",
                "oblikovati-session",
                "oblikovati-solve",
                "oblikovati-foundation",
                "oblikovati-command-core",
            ],
            &[],
            false,
            true,
            7,
        )),
        _ => None,
    }
}
