// SPDX-License-Identifier: GPL-2.0-only
//! Ported pinned `MCAD-Scenarios` for the `assembly` area (#4302).

use crate::areas::PortedScenario;

pub const SCENARIOS: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "assembly-document-basics/assembly-document-basics.feature",
        scenario_name: "Switch between open assembly documents with unique tab names",
    },
    PortedScenario {
        feature_rel: "assembly-document-creation/assembly-document-creation.feature",
        scenario_name: "Create a metric assembly from the standard template",
    },
    PortedScenario {
        feature_rel: "assembly-document-loading/assembly-document-loading.feature",
        scenario_name: "Inspect and toggle express loading options for an assembly",
    },
    PortedScenario {
        feature_rel: "assembly-document-saving/assembly-document-saving.feature",
        scenario_name: "Inspect and cancel the first save of an assembly",
    },
    PortedScenario {
        feature_rel: "assembly-browser-tree/assembly-browser-tree.feature",
        scenario_name: "Toggle a browser branch without changing the model view",
    },
    PortedScenario {
        feature_rel: "assembly-root-context-menu/assembly-root-context-menu.feature",
        scenario_name: "Open and dismiss the assembly root context menu",
    },
    PortedScenario {
        feature_rel: "assembly-component-placement/assembly-component-placement.feature",
        scenario_name: "Place one component and cancel the next placement",
    },
    PortedScenario {
        feature_rel: "assembly-free-move/assembly-free-move.feature",
        scenario_name: "Start Free Move with its shortcut and exit without moving",
    },
    PortedScenario {
        feature_rel: "assembly-finish/assembly-finish.feature",
        scenario_name: "Open and cancel the Finish properties panel",
    },
    PortedScenario {
        feature_rel: "common-occurrence-context-menu/common-occurrence-context-menu.feature",
        scenario_name: "Toggle a checked occurrence command and restore it",
    },
    PortedScenario {
        feature_rel: "occurrence-browser-tree/occurrence-browser-tree.feature",
        scenario_name: "Toggle the occurrence browser branch",
    },
    PortedScenario {
        feature_rel: "occurrence-enabled/occurrence-enabled.feature",
        scenario_name: "Toggle occurrence enabled state from the browser context menu",
    },
    PortedScenario {
        feature_rel: "occurrence-grounding/occurrence-grounding.feature",
        scenario_name: "Toggle grounding from the occurrence context menu",
    },
    PortedScenario {
        feature_rel: "occurrence-selection/occurrence-selection.feature",
        scenario_name: "Pick a component occurrence in the viewport",
    },
    PortedScenario {
        feature_rel: "occurrence-suppression/occurrence-suppression.feature",
        scenario_name: "Suppress one of two overlapping occurrences and restore it",
    },
    PortedScenario {
        feature_rel: "occurrence-visibility/occurrence-visibility.feature",
        scenario_name: "Toggle occurrence visibility from the browser context menu",
    },
    PortedScenario {
        feature_rel: "assembly-component-copy/assembly-component-copy.feature",
        scenario_name: "Select a component for copying",
    },
    PortedScenario {
        feature_rel: "assembly-component-mirror/assembly-component-mirror.feature",
        scenario_name: "Select a component and an origin mirror plane",
    },
    PortedScenario {
        feature_rel: "assembly-component-pattern/assembly-component-pattern.feature",
        scenario_name: "Create a one-direction rectangular component pattern",
    },
    PortedScenario {
        feature_rel: "assembly-bill-of-materials/assembly-bill-of-materials.feature",
        scenario_name: "Inspect Model Data for an assembly",
    },
    PortedScenario {
        feature_rel: "assembly-simplify/assembly-simplify.feature",
        scenario_name: "Simplify requires the assembly to be saved",
    },
    PortedScenario {
        feature_rel: "assembly-in-place-component/assembly-in-place-component.feature",
        scenario_name: "Inspect the in-place component dialog and BOM structures",
    },
    PortedScenario {
        feature_rel: "assembly-joint-dialog/assembly-joint-dialog.feature",
        scenario_name: "Open and cancel Joint before choosing a second origin",
    },
    PortedScenario {
        feature_rel: "assembly-constraint-dialog/assembly-constraint-dialog.feature",
        scenario_name: "Open and cancel constraint setup without geometry",
    },
    PortedScenario {
        feature_rel: "assembly-constraint-set/assembly-constraint-set.feature",
        scenario_name: "Keep requesting the first Constraint Set reference after the captured face and occurrence clicks",
    },
    PortedScenario {
        feature_rel: "common-relationship-conflict/common-relationship-conflict.feature",
        scenario_name: "Return to placement to edit a conflicting relationship",
    },
    PortedScenario {
        feature_rel: "common-relationship-drive/common-relationship-drive.feature",
        scenario_name: "Inspect and cancel the shared Drive window",
    },
    PortedScenario {
        feature_rel: "common-relationship-edit/common-relationship-edit.feature",
        scenario_name: "Cancel a joint edit after a visible component preview",
    },
    PortedScenario {
        feature_rel: "common-relationship-other-half/common-relationship-other-half.feature",
        scenario_name: "Navigate from a relationship to an occurrence entry",
    },
    PortedScenario {
        feature_rel: "common-relationship-placement/common-relationship-placement.feature",
        scenario_name: "Open and cancel placement before selecting geometry",
    },
    PortedScenario {
        feature_rel: "common-relationship-suppression/common-relationship-suppression.feature",
        scenario_name: "Restore a suppressed relationship from its editor",
    },
    PortedScenario {
        feature_rel: "common-relationship-visibility/common-relationship-visibility.feature",
        scenario_name: "Toggle a relationship glyph from the browser",
    },
];
