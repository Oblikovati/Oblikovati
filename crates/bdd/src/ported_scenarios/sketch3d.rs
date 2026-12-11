// SPDX-License-Identifier: GPL-2.0-only
//! Ported pinned `MCAD-Scenarios` for the `sketch3d` area (#4303).

use crate::areas::PortedScenario;

pub const SCENARIOS: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "3d-transform/3d-transform.feature",
        scenario_name: "Open 3D Transform for an active sketch",
    },
    PortedScenario {
        feature_rel: "arc/arc-selection-fixture.feature",
        scenario_name: "Dismiss a spatial arc endpoint's context menu",
    },
    PortedScenario {
        feature_rel: "arc/arc.feature",
        scenario_name: "Choose the center-point construction method from the Arc flyout",
    },
    PortedScenario {
        feature_rel: "bend/bend.feature",
        scenario_name: "Read the Bend command help",
    },
    PortedScenario {
        feature_rel: "coincident/coincident.feature",
        scenario_name: "Find the active-context Coincident command",
    },
    PortedScenario {
        feature_rel: "colinear/colinear.feature",
        scenario_name: "Find Colinear in command search",
    },
    PortedScenario {
        feature_rel: "construction/construction.feature",
        scenario_name: "Find the 3D Sketch Construction format control",
    },
    PortedScenario {
        feature_rel: "curve-on-face/curve-on-face.feature",
        scenario_name: "Create a spline on a solid face and finish it at a new endpoint",
    },
    PortedScenario {
        feature_rel: "dimension/dimension.feature",
        scenario_name: "Find Dimension and Driven Dimension in command search",
    },
    PortedScenario {
        feature_rel: "equal/equal.feature",
        scenario_name: "Find Equal in command search",
    },
    PortedScenario {
        feature_rel: "equation-curve/equation-curve.feature",
        scenario_name: "Find Equation Curve in the 3D Sketch command search results",
    },
    PortedScenario {
        feature_rel: "extend/extend.feature",
        scenario_name: "Observe green feedback over a curve in Extend without a boundary",
    },
    PortedScenario {
        feature_rel: "fix/fix.feature",
        scenario_name: "Start and cancel Fix before selecting geometry",
    },
    PortedScenario {
        feature_rel: "helical-curve/helical-curve.feature",
        scenario_name: "Show Helical Curve parameters before selecting an axis",
    },
    PortedScenario {
        feature_rel: "include-geometry/include-geometry.feature",
        scenario_name: "Read the Include Geometry ribbon help",
    },
    PortedScenario {
        feature_rel: "insert-acad/insert-acad.feature",
        scenario_name: "Open the drawing import file picker",
    },
    PortedScenario {
        feature_rel: "insert-points/insert-points.feature",
        scenario_name: "Open the point-data file picker",
    },
    PortedScenario {
        feature_rel: "intersection-curve/intersection-curve.feature",
        scenario_name: "Open the intersection geometry dialog",
    },
    PortedScenario {
        feature_rel: "line/line.feature",
        scenario_name: "Start Line placement with a visible 3D coordinate triad",
    },
    PortedScenario {
        feature_rel: "mirror/mirror.feature",
        scenario_name: "Mirror a selected sketch curve across the YZ origin plane",
    },
    PortedScenario {
        feature_rel: "on-face/on-face.feature",
        scenario_name: "Find On Face without confusing it with Curve On Face",
    },
    PortedScenario {
        feature_rel: "parallel/parallel.feature",
        scenario_name: "Make two nonparallel line segments parallel",
    },
    PortedScenario {
        feature_rel: "parallel-x/parallel-x.feature",
        scenario_name: "Find X Parallel among the axis-specific constraints",
    },
    PortedScenario {
        feature_rel: "parallel-xy-plane/parallel-xy-plane.feature",
        scenario_name: "Apply XY Parallel to a free line",
    },
    PortedScenario {
        feature_rel: "parallel-xz-plane/parallel-xz-plane.feature",
        scenario_name: "Apply XZ Parallel to a straight line",
    },
    PortedScenario {
        feature_rel: "parallel-y/parallel-y.feature",
        scenario_name: "Read the Parallel with Y Axis tooltip",
    },
    PortedScenario {
        feature_rel: "parallel-yz-plane/parallel-yz-plane.feature",
        scenario_name: "Apply YZ Parallel to a free line",
    },
    PortedScenario {
        feature_rel: "parallel-z/parallel-z.feature",
        scenario_name: "Read the Parallel with Z Axis tooltip",
    },
    PortedScenario {
        feature_rel: "perpendicular/perpendicular.feature",
        scenario_name: "Find and start Perpendicular in command search",
    },
    PortedScenario {
        feature_rel: "point/point.feature",
        scenario_name: "Show coordinate fields during multiple point placements",
    },
    PortedScenario {
        feature_rel: "project-to-surface/project-to-surface.feature",
        scenario_name: "Project a selected 3D curve onto a selected face along an axis",
    },
    PortedScenario {
        feature_rel: "shared-tool-lifecycle/shared-tool-lifecycle.feature",
        scenario_name: "A plain click replaces a selected 3D sketch segment",
    },
    PortedScenario {
        feature_rel: "show-constraints/show-constraints.feature",
        scenario_name: "Find Constraint Visibility in command search",
    },
    PortedScenario {
        feature_rel: "silhouette-curve/silhouette-curve.feature",
        scenario_name: "Read the Silhouette Curve help tooltip",
    },
    PortedScenario {
        feature_rel: "smooth-g2/smooth-g2.feature",
        scenario_name: "Find Smooth (G2) in the 3D Sketch command search results",
    },
    PortedScenario {
        feature_rel: "spline/spline.feature",
        scenario_name: "Cancel a spline preview before a curve is visible",
    },
    PortedScenario {
        feature_rel: "split/split.feature",
        scenario_name: "Read Split guidance from the ribbon tooltip",
    },
    PortedScenario {
        feature_rel: "tangent/tangent.feature",
        scenario_name: "Find Tangent among the active-context commands",
    },
    PortedScenario {
        feature_rel: "trim/trim.feature",
        scenario_name: "Start Trim and cancel without selecting geometry",
    },
];
