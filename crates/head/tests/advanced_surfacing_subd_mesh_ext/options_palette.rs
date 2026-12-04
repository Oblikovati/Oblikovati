// SPDX-License-Identifier: GPL-2.0-only
//! Palette-entry and direct-start tool option descriptors for extended SubD & Hybrid Mesh BDD
//! scenarios (M49 Wave 10-D; Refs #4257, #4258, #4261).

use super::options::ToolOptionSpec;

pub(super) const PALETTE_SPECS: &[ToolOptionSpec] = &[
    ToolOptionSpec {
        tool_key: "Fit Scan",
        modal_title: "Fit Scan Control",
        prompt: Some("Select surface to fit, or enter a position on scan data using a snap mode."),
        direct_start: false,
        required_tokens: &[
            "Fit Scan Control",
            "Projection direction: Surface Normal",
            "U degree 5, V degree 5",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Collar",
        modal_title: "Mesh Collar Control",
        prompt: Some("Select a mesh."),
        direct_start: false,
        required_tokens: &[
            "Mesh Collar Control",
            "Width 25.0000; Spans Per Segment 3",
            "Create History on; Auto Update on",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Edge Reconstruct",
        modal_title: "Mesh Edge Reconstruct Control",
        prompt: Some(
            "Pick at least one mesh and, optionally, one or more surfaces. Press Accept when done.",
        ),
        direct_start: false,
        required_tokens: &[
            "Mesh Edge Reconstruct Control",
            "Surface edge distance 10.0000",
            "Sampling factor 0.5000",
            "Create Fillet: off",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Extract Theoretical Intersection",
        modal_title: "Mesh Extract Theoretical Intersection",
        prompt: Some("Pick a mesh."),
        direct_start: false,
        required_tokens: &[
            "Mesh Extract Theoretical Intersection",
            "Theoretical Intersection (curve output): on",
            "Tangent line distance 20.0000",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Offset",
        modal_title: "Mesh Offset Control",
        prompt: Some("Select a mesh."),
        direct_start: false,
        required_tokens: &[
            "Mesh Offset Control",
            "Distance 10.0000",
            "Output: Solid (default) or Offset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Patch",
        modal_title: "Mesh Patch Control",
        prompt: Some("Select a mesh."),
        direct_start: false,
        required_tokens: &[
            "Mesh Patch Control",
            "Max edge length 10.0000",
            "Stitch tolerance 0.5000",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Positioning",
        modal_title: "Mesh Positioning Control",
        prompt: Some("Select a mesh to transform."),
        direct_start: false,
        required_tokens: &[
            "Mesh Positioning Control",
            "Deviation Average",
            "Buttons: Reset, Go, Undo All",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Repair",
        modal_title: "Mesh Repair Control",
        prompt: Some("Pick a mesh to repair."),
        direct_start: false,
        required_tokens: &[
            "Mesh Repair Control",
            "Number of triangles, vertices, boundaries and components",
            "Viewport buttons: Check and Repair",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Stitch",
        modal_title: "Mesh Stitch Control",
        prompt: Some("Pick a mesh with seams to stitch."),
        direct_start: false,
        required_tokens: &["Mesh Stitch Control", "Tolerance 0.5000"],
    },
    ToolOptionSpec {
        tool_key: "Mesh Subset",
        modal_title: "Mesh Subset Control",
        prompt: Some("Select a mesh."),
        direct_start: false,
        required_tokens: &[
            "Mesh Subset Control",
            "Selection mode: Normal Angle",
            "Max angle 3.0000",
        ],
    },
    ToolOptionSpec {
        tool_key: "Modify Subdiv Crease",
        modal_title: "Modify Subdiv Crease",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Creases flyout",
            "Crease Subdiv Edge",
            "Uncrease Subdiv Edge",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Control Cage Visibility",
        modal_title: "Subdiv Control Cage Visibility",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Subdiv Controls Visible",
            "Subdiv Controls Invisible",
            "Subdiv Controls Toggle Visibility",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Primitives",
        modal_title: "Subdiv Primitives",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Subdiv Cylinder: Spans Radial 8; Spans Z 1",
            "Subdiv Box: Spans X 1; Spans Y 1; Spans Z 1",
            "Subdiv Plane: Spans X 2; Spans Y 2",
            "Subdiv Torus: Spans Minor Radius 8; Spans Major Radius 8",
        ],
    },
    ToolOptionSpec {
        tool_key: "Surface from Mesh",
        modal_title: "Surface From Mesh Control",
        prompt: Some("Select a mesh."),
        direct_start: false,
        required_tokens: &[
            "Surface From Mesh Control",
            "U Degree 3; V Degree 3",
            "Max angle to normal 3.0000",
        ],
    },
];

pub(super) const DIRECT_SPECS: &[ToolOptionSpec] = &[
    ToolOptionSpec {
        tool_key: "Mesh Intersect",
        modal_title: "",
        prompt: Some("Select meshes or surfaces to intersect"),
        direct_start: true,
        required_tokens: &[],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Unweld Edges",
        modal_title: "",
        prompt: None,
        direct_start: true,
        required_tokens: &[],
    },
];
