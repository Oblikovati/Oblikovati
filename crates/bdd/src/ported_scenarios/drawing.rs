// SPDX-License-Identifier: GPL-2.0-only
//! Ported pinned `MCAD-Scenarios` for the `drawing` area (#4301).

use crate::areas::PortedScenario;

pub const SCENARIOS: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "sheets/sheets.feature",
        scenario_name: "Add a sheet and activate the first sheet",
    },
    PortedScenario {
        feature_rel: "base-view/base-view.feature",
        scenario_name: "Place a base view with a projected view",
    },
    PortedScenario {
        feature_rel: "projected-view/projected-view.feature",
        scenario_name: "Place a projected view from the parent view menu",
    },
    PortedScenario {
        feature_rel: "drawing-view-shared/drawing-view-shared.feature",
        scenario_name: "Reopen a placed drawing view for editing",
    },
    PortedScenario {
        feature_rel: "slice-view/slice-view.feature",
        scenario_name: "Inspect Slice before choosing its line geometry",
    },
    PortedScenario {
        feature_rel: "section-view/section-view.feature",
        scenario_name: "Define a straight section line and open the section view form",
    },
    PortedScenario {
        feature_rel: "detail-view/detail-view.feature",
        scenario_name: "Define a circular detail and place it",
    },
    PortedScenario {
        feature_rel: "auxiliary-view/auxiliary-view.feature",
        scenario_name: "Place an auxiliary view from a linear edge",
    },
    PortedScenario {
        feature_rel: "break-view/break-view.feature",
        scenario_name: "Create a break in a projected view without propagating it",
    },
    PortedScenario {
        feature_rel: "break-out/break-out.feature",
        scenario_name: "Create the boundary sketch after starting Break Out",
    },
    PortedScenario {
        feature_rel: "crop-view/crop-view.feature",
        scenario_name: "Crop a view using a rectangle",
    },
    PortedScenario {
        feature_rel: "overlay-view/overlay-view.feature",
        scenario_name: "Open overlay settings for a placed view",
    },
    PortedScenario {
        feature_rel: "general-dimension/general-dimension.feature",
        scenario_name: "Start a general dimension",
    },
    PortedScenario {
        feature_rel: "baseline-dimension/baseline-dimension.feature",
        scenario_name: "Start baseline dimension geometry selection",
    },
    PortedScenario {
        feature_rel: "baseline-dimension-set/baseline-dimension-set.feature",
        scenario_name: "Select geometry and place a baseline dimension set",
    },
    PortedScenario {
        feature_rel: "ordinate-dimension/ordinate-dimension.feature",
        scenario_name: "Place ordinate dimensions from a view origin",
    },
    PortedScenario {
        feature_rel: "ordinate-dimension-set/ordinate-dimension-set.feature",
        scenario_name: "Place an ordinate set from an existing origin",
    },
    PortedScenario {
        feature_rel: "general-table/general-table.feature",
        scenario_name: "Configure and place an empty table",
    },
    PortedScenario {
        feature_rel: "leader-text/leader-text.feature",
        scenario_name: "Place a note with an edge-attached leader",
    },
    PortedScenario {
        feature_rel: "text-note/text-note.feature",
        scenario_name: "Start placing text on a sheet",
    },
];
