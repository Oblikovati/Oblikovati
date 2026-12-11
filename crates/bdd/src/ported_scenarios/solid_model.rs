// SPDX-License-Identifier: GPL-2.0-only
//! Ported pinned `MCAD-Scenarios` for the `solid-model` area (#4305).

use crate::areas::PortedScenario;

pub const SCENARIOS: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "bend-part/bend-part.feature",
        scenario_name: "Open Bend Part",
    },
    PortedScenario {
        feature_rel: "boundary-patch/boundary-patch.feature",
        scenario_name: "boundary-patch-01 Select an automatically chained boundary",
    },
    PortedScenario {
        feature_rel: "chamfer/chamfer.feature",
        scenario_name: "chamfer-01 Return to the settings after a failed chamfer",
    },
    PortedScenario {
        feature_rel: "circular-pattern/circular-pattern.feature",
        scenario_name: "circular-pattern-01",
    },
    PortedScenario {
        feature_rel: "coil/coil.feature",
        scenario_name: "coil-01 Create a coil as a new solid",
    },
    PortedScenario {
        feature_rel: "combine/combine.feature",
        scenario_name: "combine-01 Select two bodies",
    },
    PortedScenario {
        feature_rel: "content-center-feature/content-center-feature.feature",
        scenario_name: "Open placement",
    },
    PortedScenario {
        feature_rel: "copy-object/copy-object.feature",
        scenario_name: "Open Copy Object",
    },
    PortedScenario {
        feature_rel: "create-ipart/create-ipart.feature",
        scenario_name: "Add a parameter",
    },
    PortedScenario {
        feature_rel: "decal/decal.feature",
        scenario_name: "decal-01 Require an image sketch",
    },
    PortedScenario {
        feature_rel: "delete-face/delete-face.feature",
        scenario_name: "delete-face-01 Select a face",
    },
    PortedScenario {
        feature_rel: "derive/derive.feature",
        scenario_name: "derive-01 Choose a source component",
    },
    PortedScenario {
        feature_rel: "direct-edit/direct-edit.feature",
        scenario_name: "direct-edit-01 Open Direct Edit and select a face",
    },
    PortedScenario {
        feature_rel: "draft/draft.feature",
        scenario_name: "draft-01 Return to face draft after a creation failure",
    },
    PortedScenario {
        feature_rel: "edit-factory-scope/edit-factory-scope.feature",
        scenario_name: "Show scope choices",
    },
    PortedScenario {
        feature_rel: "emboss/emboss.feature",
        scenario_name: "emboss-01 Diagnose an open profile",
    },
    PortedScenario {
        feature_rel: "export-objects/export-objects.feature",
        scenario_name: "Select a body",
    },
    PortedScenario {
        feature_rel: "extend-surface/extend-surface.feature",
        scenario_name: "extend-surface-01",
    },
    PortedScenario {
        feature_rel: "extract-ifeature/extract-ifeature.feature",
        scenario_name: "Open extraction",
    },
    PortedScenario {
        feature_rel: "extrusion/extrusion.feature",
        scenario_name: "extrusion-01 Empty part entry requests a sketch plane",
    },
    PortedScenario {
        feature_rel: "feature-properties/feature-properties.feature",
        scenario_name: "Inspect available preset settings",
    },
    PortedScenario {
        feature_rel: "fillet/fillet.feature",
        scenario_name: "fillet-01 Create a constant-radius edge fillet",
    },
    PortedScenario {
        feature_rel: "finish/finish.feature",
        scenario_name: "finish-01 Select a face",
    },
    PortedScenario {
        feature_rel: "fit-mesh-face/fit-mesh-face.feature",
        scenario_name: "fit-mesh-face-01 Report an empty mesh input",
    },
    PortedScenario {
        feature_rel: "freeform-add-distance/freeform-add-distance.feature",
        scenario_name: "Open Add Distance",
    },
    PortedScenario {
        feature_rel: "freeform-align-form/freeform-align-form.feature",
        scenario_name: "Open Align Form",
    },
    PortedScenario {
        feature_rel: "freeform-box/freeform-box.feature",
        scenario_name: "Place a box",
    },
    PortedScenario {
        feature_rel: "freeform-bridge/freeform-bridge.feature",
        scenario_name: "Open Bridge",
    },
    PortedScenario {
        feature_rel: "freeform-convert/freeform-convert.feature",
        scenario_name: "Open Convert to Freeform",
    },
    PortedScenario {
        feature_rel: "freeform-crease-edges/freeform-crease-edges.feature",
        scenario_name: "Select and accept an edge crease",
    },
    PortedScenario {
        feature_rel: "freeform-cylinder/freeform-cylinder.feature",
        scenario_name: "Place a freeform cylinder",
    },
    PortedScenario {
        feature_rel: "freeform-edit-form/freeform-edit-form.feature",
        scenario_name: "Open Edit Form",
    },
    PortedScenario {
        feature_rel: "freeform-face/freeform-face.feature",
        scenario_name: "Open Face with its initial choices",
    },
    PortedScenario {
        feature_rel: "freeform-flatten/freeform-flatten.feature",
        scenario_name: "Open Flatten",
    },
    PortedScenario {
        feature_rel: "freeform-insert-edge/freeform-insert-edge.feature",
        scenario_name: "Open Insert Edge",
    },
    PortedScenario {
        feature_rel: "freeform-make-uniform/freeform-make-uniform.feature",
        scenario_name: "Open Make Uniform",
    },
    PortedScenario {
        feature_rel: "freeform-match-edge/freeform-match-edge.feature",
        scenario_name: "Open Match Edge",
    },
    PortedScenario {
        feature_rel: "freeform-merge-edges/freeform-merge-edges.feature",
        scenario_name: "Open Merge Edges",
    },
    PortedScenario {
        feature_rel: "freeform-mirror/freeform-mirror.feature",
        scenario_name: "Open Freeform Mirror",
    },
    PortedScenario {
        feature_rel: "freeform-plane/freeform-plane.feature",
        scenario_name: "Place a freeform plane",
    },
    PortedScenario {
        feature_rel: "freeform-quadball/freeform-quadball.feature",
        scenario_name: "Place a Quadball",
    },
    PortedScenario {
        feature_rel: "freeform-select-through/freeform-select-through.feature",
        scenario_name: "Toggle Select Through off",
    },
    PortedScenario {
        feature_rel: "freeform-sphere/freeform-sphere.feature",
        scenario_name: "Place a sphere",
    },
    PortedScenario {
        feature_rel: "freeform-subdivide/freeform-subdivide.feature",
        scenario_name: "Open Subdivide",
    },
    PortedScenario {
        feature_rel: "freeform-symmetry/freeform-symmetry.feature",
        scenario_name: "Open the command",
    },
    PortedScenario {
        feature_rel: "freeform-thicken/freeform-thicken.feature",
        scenario_name: "Open Freeform Thicken",
    },
    PortedScenario {
        feature_rel: "freeform-toggle-smooth/freeform-toggle-smooth.feature",
        scenario_name: "Switch to faceted view",
    },
    PortedScenario {
        feature_rel: "freeform-toggle-translucent/freeform-toggle-translucent.feature",
        scenario_name: "Enable translucent display",
    },
    PortedScenario {
        feature_rel: "freeform-torus/freeform-torus.feature",
        scenario_name: "Place a torus",
    },
    PortedScenario {
        feature_rel: "freeform-weld-vertices/freeform-weld-vertices.feature",
        scenario_name: "Open Weld Vertices",
    },
    PortedScenario {
        feature_rel: "hole/hole.feature",
        scenario_name: "hole-01 Create a simple hole on a planar face",
    },
    PortedScenario {
        feature_rel: "ifeature-boss-round/ifeature-boss-round.feature",
        scenario_name: "Open and position",
    },
    PortedScenario {
        feature_rel: "imate/imate.feature",
        scenario_name: "Create an iMate on a face",
    },
    PortedScenario {
        feature_rel: "import/import.feature",
        scenario_name: "import-01 Open the picker",
    },
    PortedScenario {
        feature_rel: "insert-ifeature/insert-ifeature.feature",
        scenario_name: "Choose an iFeature file",
    },
    PortedScenario {
        feature_rel: "loft/loft.feature",
        scenario_name: "loft-01 Invoke Loft in an empty part",
    },
    PortedScenario {
        feature_rel: "mark/mark.feature",
        scenario_name: "mark-01 Multiple solid bodies",
    },
    PortedScenario {
        feature_rel: "mirror/mirror.feature",
        scenario_name: "Mirror a feature",
    },
    PortedScenario {
        feature_rel: "move-bodies/move-bodies.feature",
        scenario_name: "Open Move Bodies",
    },
    PortedScenario {
        feature_rel: "profile-selection/profile-selection.feature",
        scenario_name: "Hover the interior of different bounded regions",
    },
    PortedScenario {
        feature_rel: "projection-fixtures/projection-fixtures.feature",
        scenario_name: "solid-projection-fixture-01 Prepare a rectangular source",
    },
    PortedScenario {
        feature_rel: "rectangular-pattern/rectangular-pattern.feature",
        scenario_name: "rectangular-pattern-01",
    },
    PortedScenario {
        feature_rel: "repair-bodies/repair-bodies.feature",
        scenario_name: "repair-bodies-01 Open Repair Bodies",
    },
    PortedScenario {
        feature_rel: "replace-face/replace-face.feature",
        scenario_name: "replace-face-01 Open Replace Face",
    },
    PortedScenario {
        feature_rel: "revolve/revolve.feature",
        scenario_name: "revolve-01 Prepare a sketch when Revolve starts in an empty part",
    },
    PortedScenario {
        feature_rel: "rib/rib.feature",
        scenario_name: "rib-01 Require a visible sketch",
    },
    PortedScenario {
        feature_rel: "ruled-surface/ruled-surface.feature",
        scenario_name: "ruled-surface-01",
    },
    PortedScenario {
        feature_rel: "sculpt/sculpt.feature",
        scenario_name: "sculpt-01 Select a surface and solid",
    },
    PortedScenario {
        feature_rel: "shape-generator/shape-generator.feature",
        scenario_name: "Enter Shape Generator",
    },
    PortedScenario {
        feature_rel: "shell/shell.feature",
        scenario_name: "shell-01 Create and edits an open shell",
    },
    PortedScenario {
        feature_rel: "simplify/simplify.feature",
        scenario_name: "Open Simplify",
    },
    PortedScenario {
        feature_rel: "sketch-driven-pattern/sketch-driven-pattern.feature",
        scenario_name: "sketch-driven-pattern-01 Select a two-point sketch",
    },
    PortedScenario {
        feature_rel: "slot/slot.feature",
        scenario_name: "slot-01 Place a slot on a planar face",
    },
    PortedScenario {
        feature_rel: "split/split.feature",
        scenario_name: "split-01 Select a sketch curve and all faces",
    },
    PortedScenario {
        feature_rel: "stitch/stitch.feature",
        scenario_name: "stitch-01 Select two surfaces",
    },
    PortedScenario {
        feature_rel: "surface-trim/surface-trim.feature",
        scenario_name: "surface-trim-01 Select a cutting plane and removal region",
    },
    PortedScenario {
        feature_rel: "sweep/sweep.feature",
        scenario_name: "sweep-01 Invoke Sweep in an empty part",
    },
    PortedScenario {
        feature_rel: "sweep-helical-spring/spring.feature",
        scenario_name: "Create a spring from a helical 3D sketch and a circular profile",
    },
    PortedScenario {
        feature_rel: "thicken-offset/thicken-offset.feature",
        scenario_name: "thicken-offset-01 Create a new solid from a planar face",
    },
    PortedScenario {
        feature_rel: "thread/thread.feature",
        scenario_name: "thread-01 Report that a part has no threadable faces",
    },
    PortedScenario {
        feature_rel: "unwrap/unwrap.feature",
        scenario_name: "unwrap-01 Inspect required inputs and defaults",
    },
    PortedScenario {
        feature_rel: "user-coordinate-system/user-coordinate-system.feature",
        scenario_name: "user-coordinate-system-01 Begin defining a coordinate system",
    },
    PortedScenario {
        feature_rel: "viewport-feature-interaction/viewport-feature-interaction.feature",
        scenario_name: "Pick requested model geometry for a feature tool",
    },
    PortedScenario {
        feature_rel: "viewport-feature-picking/viewport-feature-picking.feature",
        scenario_name: "Select a solid in a body-selection field",
    },
    PortedScenario {
        feature_rel: "work-axis/work-axis.feature",
        scenario_name: "work-axis-01 Create an axis through two points",
    },
    PortedScenario {
        feature_rel: "work-plane/work-plane.feature",
        scenario_name: "work-plane-01 Create an offset work plane",
    },
    PortedScenario {
        feature_rel: "work-point/work-point.feature",
        scenario_name: "work-point-01 Select a vertex for a work point",
    },
];
