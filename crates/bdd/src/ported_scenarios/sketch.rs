// SPDX-License-Identifier: GPL-2.0-only
//! Ported pinned `MCAD-Scenarios` for the `sketch` area (#4306).

use crate::areas::PortedScenario;

pub const SCENARIOS: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "acad-import/scenario.feature",
        scenario_name: "acad-import-01 Import and measure a drawing",
    },
    PortedScenario {
        feature_rel: "arc-center-point/scenario.feature",
        scenario_name: "arc-center-point-01 Commit the intended result",
    },
    PortedScenario {
        feature_rel: "arc-tangent/scenario.feature",
        scenario_name: "arc-tangent-01 Create a line-connected tangent arc",
    },
    PortedScenario {
        feature_rel: "arc-three-point/scenario.feature",
        scenario_name: "arc-three-point-01 Commit the intended result",
    },
    PortedScenario {
        feature_rel: "auto-dimension/scenario.feature",
        scenario_name: "auto-dimension-01 Add and undo a diameter on a single circle",
    },
    PortedScenario {
        feature_rel: "block-properties/scenario.feature",
        scenario_name: "block-properties-01 Accept a color change",
    },
    PortedScenario {
        feature_rel: "bridge-curve/scenario.feature",
        scenario_name: "bridge-curve-01 Connect the recorded spline sources",
    },
    PortedScenario {
        feature_rel: "centerline/scenario.feature",
        scenario_name: "centerline-01 Convert a regular line",
    },
    PortedScenario {
        feature_rel: "chamfer/scenario.feature",
        scenario_name: "Inspect the three chamfer methods",
    },
    PortedScenario {
        feature_rel: "circle-center-point/scenario.feature",
        scenario_name: "circle-center-point-10 Enter a diameter during circle creation",
    },
    PortedScenario {
        feature_rel: "circle-tangent/scenario.feature",
        scenario_name: "circle-tangent-01 Commit the intended result",
    },
    PortedScenario {
        feature_rel: "coincident/scenario.feature",
        scenario_name: "coincident-06 Cancel then constrain a point to an overlapping line",
    },
    PortedScenario {
        feature_rel: "collinear/scenario.feature",
        scenario_name: "collinear-01 Align two free line segments",
    },
    PortedScenario {
        feature_rel: "concentric/scenario.feature",
        scenario_name: "concentric-02 Reject concentricity between dimensioned separated slot caps",
    },
    PortedScenario {
        feature_rel: "constraint-glyph-hover/constraint-glyph-hover.feature",
        scenario_name: "Pick a parallel constraint and inspect its related geometry",
    },
    PortedScenario {
        feature_rel: "constraint-inference-scope/scenario.feature",
        scenario_name: "constraint-inference-scope-06 Accept and reopen selected inference geometry",
    },
    PortedScenario {
        feature_rel: "constraint-settings/scenario.feature",
        scenario_name: "constraint-settings-01 Commit the intended inference settings",
    },
    PortedScenario {
        feature_rel: "constraint-state-display/scenario.feature",
        scenario_name: "constraint-state-display-01 Colour sketch geometry by constraint state",
    },
    PortedScenario {
        feature_rel: "construction/scenario.feature",
        scenario_name: "construction-01 Convert a regular circle",
    },
    PortedScenario {
        feature_rel: "copy/scenario.feature",
        scenario_name: "copy-01 Canvas placement retains original geometry",
    },
    PortedScenario {
        feature_rel: "create-block/scenario.feature",
        scenario_name: "create-block-01 Create a block from selected rectangle edges",
    },
    PortedScenario {
        feature_rel: "degrees-of-freedom/scenario.feature",
        scenario_name: "degrees-of-freedom-01 Show indicators on a rectangle",
    },
    PortedScenario {
        feature_rel: "dimension-aligned/scenario.feature",
        scenario_name: "dimension-aligned-07 Accept zero after an explicit Aligned menu choice",
    },
    PortedScenario {
        feature_rel: "dimension-angular/scenario.feature",
        scenario_name: "dimension-angular-08 Accept and measure a fresh acute driving angle",
    },
    PortedScenario {
        feature_rel: "dimension-arc-length/scenario.feature",
        scenario_name: "dimension-arc-length-01 Drive the radius-constrained arc to length 12",
    },
    PortedScenario {
        feature_rel: "dimension-diameter/scenario.feature",
        scenario_name: "dimension-diameter-10 Choose Diameter and cancel its unplaced arc preview",
    },
    PortedScenario {
        feature_rel: "dimension-driven/scenario.feature",
        scenario_name: "dimension-driven-01 Create a redundant aligned length as driven",
    },
    PortedScenario {
        feature_rel: "dimension-edit/scenario.feature",
        scenario_name: "dimension-edit-01 Accept a zero replacement in the d1 value editor",
    },
    PortedScenario {
        feature_rel: "dimension-expression/scenario.feature",
        scenario_name: "dimension-expression-01 Accept and retain a multiplied parameter reference",
    },
    PortedScenario {
        feature_rel: "dimension-linear/scenario.feature",
        scenario_name: "dimension-linear-08 Select Horizontal and measure its resulting component",
    },
    PortedScenario {
        feature_rel: "dimension-radius/scenario.feature",
        scenario_name: "dimension-radius-12 Inspect the arc dimension types and cancel a Radius preview",
    },
    PortedScenario {
        feature_rel: "dimension-settings/scenario.feature",
        scenario_name: "dimension-settings-01 Open the value editor when creating a diameter",
    },
    PortedScenario {
        feature_rel: "edit-coordinate-system/scenario.feature",
        scenario_name: "edit-coordinate-system-01 Open the finished sketch editor",
    },
    PortedScenario {
        feature_rel: "ellipse/scenario.feature",
        scenario_name: "ellipse-01 Create an ellipse from three defining points",
    },
    PortedScenario {
        feature_rel: "equal/scenario.feature",
        scenario_name: "equal-01 Apply Equal to adjacent rectangle edges",
    },
    PortedScenario {
        feature_rel: "equation-curve/scenario.feature",
        scenario_name: "equation-curve-01 Commit the recorded Cartesian parametric expression",
    },
    PortedScenario {
        feature_rel: "explode-block/scenario.feature",
        scenario_name: "explode-block-01 acceptance",
    },
    PortedScenario {
        feature_rel: "extend/scenario.feature",
        scenario_name: "Extend a horizontal segment to a vertical boundary",
    },
    PortedScenario {
        feature_rel: "fillet/scenario.feature",
        scenario_name: "fillet-01 Accept a line-pair corner",
    },
    PortedScenario {
        feature_rel: "fix/scenario.feature",
        scenario_name: "fix-01 Fix a standalone point",
    },
    PortedScenario {
        feature_rel: "geometry-format/scenario.feature",
        scenario_name: "geometry-format-01 acceptance",
    },
    PortedScenario {
        feature_rel: "geometry-properties/scenario.feature",
        scenario_name: "geometry-properties-01 Inspect line pattern and weight selectors",
    },
    PortedScenario {
        feature_rel: "geometry-text/scenario.feature",
        scenario_name: "geometry-text-01 Accept the arc direction without separate Update",
    },
    PortedScenario {
        feature_rel: "horizontal/scenario.feature",
        scenario_name: "horizontal-01 Apply Horizontal to an oblique rectangle edge",
    },
    PortedScenario {
        feature_rel: "image/scenario.feature",
        scenario_name: "image-01 Place the BMP with Link unchecked",
    },
    PortedScenario {
        feature_rel: "insert-block/scenario.feature",
        scenario_name: "insert-block-01 Place a block instance",
    },
    PortedScenario {
        feature_rel: "line/scenario.feature",
        scenario_name: "line-01 Commit the intended result",
    },
    PortedScenario {
        feature_rel: "line-midpoint/scenario.feature",
        scenario_name: "line-midpoint-06 Cancel after selecting a midpoint",
    },
    PortedScenario {
        feature_rel: "measure-entity-picking/measure-entity-picking.feature",
        scenario_name: "Distinguish an arc midpoint pick from a curve pick",
    },
    PortedScenario {
        feature_rel: "mirror/scenario.feature",
        scenario_name: "mirror-13 Resize the source and observe the reflected circle",
    },
    PortedScenario {
        feature_rel: "move/scenario.feature",
        scenario_name: "move-06 Enter a precise ellipse Move endpoint",
    },
    PortedScenario {
        feature_rel: "new-sketch/scenario.feature",
        scenario_name: "new-sketch-01 Create a sketch on a named origin plane",
    },
    PortedScenario {
        feature_rel: "offset/scenario.feature",
        scenario_name: "Create an inner offset from a projected circle",
    },
    PortedScenario {
        feature_rel: "parallel/scenario.feature",
        scenario_name: "parallel-01 Align two free line directions",
    },
    PortedScenario {
        feature_rel: "pattern-circular/scenario.feature",
        scenario_name: "pattern-circular-33 Retain fractional count after disk reopen",
    },
    PortedScenario {
        feature_rel: "pattern-rectangular/scenario.feature",
        scenario_name: "pattern-rectangular-01 Commit a three-by-two result",
    },
    PortedScenario {
        feature_rel: "perpendicular/scenario.feature",
        scenario_name: "perpendicular-01 Align two independent line directions",
    },
    PortedScenario {
        feature_rel: "point/scenario.feature",
        scenario_name: "point-03 Cancel before placing a point",
    },
    PortedScenario {
        feature_rel: "points-import/scenario.feature",
        scenario_name: "points-import-01 Import three point markers",
    },
    PortedScenario {
        feature_rel: "polygon/scenario.feature",
        scenario_name: "polygon-01 Accept the recorded six-side Inscribed profile",
    },
    PortedScenario {
        feature_rel: "precise-input/scenario.feature",
        scenario_name: "precise-input-06 Inspect and switch reference modes",
    },
    PortedScenario {
        feature_rel: "project-cut-edges/scenario.feature",
        scenario_name: "project-cut-edges-01 Create a cylindrical intersection",
    },
    PortedScenario {
        feature_rel: "project-dwg-geometry/scenario.feature",
        scenario_name: "project-dwg-geometry-02 Cancel without an eligible underlay",
    },
    PortedScenario {
        feature_rel: "project-flat-pattern/scenario.feature",
        scenario_name: "project-flat-pattern-01 Disable the command in an ordinary part sketch",
    },
    PortedScenario {
        feature_rel: "project-geometry/scenario.feature",
        scenario_name: "project-geometry-01 Project a source circle into a separate sketch",
    },
    PortedScenario {
        feature_rel: "project-to-3d-sketch/scenario.feature",
        scenario_name: "project-to-3d-sketch-01 Project to a selected face",
    },
    PortedScenario {
        feature_rel: "rectangle-center/scenario.feature",
        scenario_name: "rectangle-center-01 Commit the intended result",
    },
    PortedScenario {
        feature_rel: "rectangle-three-point/scenario.feature",
        scenario_name: "rectangle-three-point-01 Create an oriented rectangle",
    },
    PortedScenario {
        feature_rel: "rectangle-three-point-center/scenario.feature",
        scenario_name: "rectangle-three-point-center-01 Create from three points",
    },
    PortedScenario {
        feature_rel: "rectangle-two-point/scenario.feature",
        scenario_name: "rectangle-two-point-01 Create a rectangle from opposite corners",
    },
    PortedScenario {
        feature_rel: "region-properties/scenario.feature",
        scenario_name: "region-properties-01 Open with no region selected",
    },
    PortedScenario {
        feature_rel: "rotate/scenario.feature",
        scenario_name: "rotate-01 Apply a ninety-degree circle rotation",
    },
    PortedScenario {
        feature_rel: "scale/scenario.feature",
        scenario_name: "scale-01 Apply center-based factor two to a circle",
    },
    PortedScenario {
        feature_rel: "shared-tool-lifecycle/shared-tool-lifecycle.feature",
        scenario_name: "End repeated sketch placement after accepting geometry",
    },
    PortedScenario {
        feature_rel: "sketch-doctor/scenario.feature",
        scenario_name: "sketch-doctor-08 Diagnose only open loops",
    },
    PortedScenario {
        feature_rel: "sketch-preferences/scenario.feature",
        scenario_name: "Inspect initial-dimension auto-scale preference",
    },
    PortedScenario {
        feature_rel: "sketch-visibility/scenario.feature",
        scenario_name: "sketch-visibility-01 Hide surrounding model while retaining active sketch display",
    },
    PortedScenario {
        feature_rel: "slot-arc/scenario.feature",
        scenario_name: "slot-arc-01 Record pointer-defined curved slot creation",
    },
    PortedScenario {
        feature_rel: "slot-center-point/scenario.feature",
        scenario_name: "slot-center-point-10 Close inherited Precise Input while retaining the chosen center",
    },
    PortedScenario {
        feature_rel: "slot-center-point-arc/scenario.feature",
        scenario_name: "slot-center-point-arc-01 Create from selected points",
    },
    PortedScenario {
        feature_rel: "slot-center-to-center/scenario.feature",
        scenario_name: "slot-center-to-center-10 Record the accepted numeric trial and its side effect",
    },
    PortedScenario {
        feature_rel: "slot-overall/scenario.feature",
        scenario_name: "slot-overall-11 Reject width larger than entered length in the fixture",
    },
    PortedScenario {
        feature_rel: "smooth/scenario.feature",
        scenario_name: "smooth-06 Identify G2 command and cancel a first-curve selection",
    },
    PortedScenario {
        feature_rel: "snap-to-grid/scenario.feature",
        scenario_name: "snap-to-grid-01 Enable snapping",
    },
    PortedScenario {
        feature_rel: "spline-control-vertex/scenario.feature",
        scenario_name: "spline-control-vertex-01 Accept the initial four-vertex curve",
    },
    PortedScenario {
        feature_rel: "spline-interpolation/scenario.feature",
        scenario_name: "spline-interpolation-01 Commit three fit points with the green check",
    },
    PortedScenario {
        feature_rel: "split/scenario.feature",
        scenario_name: "Split a line at intersections with an arc",
    },
    PortedScenario {
        feature_rel: "stretch/scenario.feature",
        scenario_name: "stretch-01 Move a selected boundary while retaining its connections",
    },
    PortedScenario {
        feature_rel: "symmetric/scenario.feature",
        scenario_name: "symmetric-01 Commit isolated-point symmetry with measured supporting axis",
    },
    PortedScenario {
        feature_rel: "tangent/scenario.feature",
        scenario_name: "tangent-01 Apply Tangent to the midpoint line and fixed circle",
    },
    PortedScenario {
        feature_rel: "text/scenario.feature",
        scenario_name: "text-01 Commit the intended result",
    },
    PortedScenario {
        feature_rel: "trim/scenario.feature",
        scenario_name: "trim-01 Retain the lower circular portion",
    },
    PortedScenario {
        feature_rel: "vertical/scenario.feature",
        scenario_name: "vertical-01 Apply Vertical to a rectangle edge",
    },
    PortedScenario {
        feature_rel: "viewport-entity-interaction/viewport-entity-interaction.feature",
        scenario_name: "Show hover feedback for a sketch curve offered to a selection tool",
    },
];
