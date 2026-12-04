// SPDX-License-Identifier: GPL-2.0-only
//! Typed option-window descriptors and direct-start tool definitions for M49 Wave 10-A
//! Navigation, Picking & Construction BDD scenarios (#4248, #4260, #4261).

#[derive(Clone, Debug)]
pub(super) struct ToolOptionModal {
    pub title: &'static str,
    pub buttons: &'static [&'static str],
    pub expected_fragments: &'static [&'static str],
    pub prompt: Option<&'static str>,
}

impl ToolOptionModal {
    pub(super) fn open_by_name(name: &str) -> Option<Self> {
        let modal = match name {
            "Construction Point" => Self {
                title: "Construction Point Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &["Show Name: off", "Buttons: Reset, Cancel, Go"],
                prompt: None,
            },
            "Construction Vector" => Self {
                title: "Construction Vector Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &["Show Name: off", "Buttons: Reset, Cancel, Go"],
                prompt: None,
            },
            "Grid Preset" => Self {
                title: "Preset Grid Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "Windows: All (default) or Current",
                    "Grid Spacing 100.0000 mm",
                    "Subdivisions 1",
                    "Perspective Grid Extent 1000.00 mm",
                    "Corner Perspective Grid: on",
                    "Labels: off",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Pick Chain" => Self {
                title: "Pick Chain Control",
                buttons: &["Reset", "Clear"],
                expected_fragments: &[
                    "Continuity: G0 Position",
                    "Use Construction off",
                    "Maximum Gap G0 0.0100",
                    "Tangent Angle G1 0.1000",
                    "Surfaces on; Curves on; Curves on Surface on",
                    "Buttons: Reset, Clear",
                    "Pick initial surface or curve on surface.",
                ],
                prompt: Some("Pick initial surface or curve on surface."),
            },
            "Pick Component" => Self {
                title: "Pick Component Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "All On and All Off buttons",
                    "Curves, Construction Objects, Shells, Surfaces, Meshes, Lights, Sections, Others",
                    "Multi Span, Single Span, Trimmed or All (default)",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Pick Curve on Surface" => Self {
                title: "Pick Curve on Surface Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &["Visual on; Geometry on", "Buttons: Reset, Cancel, Go"],
                prompt: None,
            },
            "Pick Edit Point" => Self {
                title: "Pick Edit Point Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &["Use Lasso: off", "Buttons: Reset, Cancel, Go"],
                prompt: None,
            },
            "Pick Locator" => Self {
                title: "Pick Locator Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "Measurement on; Others on; Deviation on",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Pick Object" => Self {
                title: "Pick Object Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "Box-select with click-drag",
                    "Selecting with click-release",
                    "Filter unpickable layers",
                    "Filter Off",
                    "Filter Enabled",
                    "Toggle",
                    "Add",
                    "Unpick",
                ],
                prompt: None,
            },
            "Pick Reference" => Self {
                title: "Pick Reference Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "Alternative, File, Layer, Object or Component (default)",
                    "Curves, Surfaces, Shells, Meshes",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Azimuth/Elevation" => Self {
                title: "Azimuth/Elevation Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "219.2943, -219.2943, 219.2943",
                    "Zoom 44.0000",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "View Both" | "View Flip" => Self {
                title: "View Flip/Both Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "Axis: XZ Plane (default), XY Plane or YZ Plane",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Look At" => Self {
                title: "Look At Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "Fit to View: on",
                    "Exclude Lights: off; Exclude Textures: off",
                    "Include Symmetric Objects: on",
                    "Orient to Ground Plane: off",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Twist" => Self {
                title: "Twist Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "219.2943, -219.2943, 219.2943",
                    "Zoom 44.0000",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Yaw/Pitch" => Self {
                title: "Yaw/Pitch Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "219.2943, -219.2943, 219.2943",
                    "Zoom 44.0000",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Zoom" => Self {
                title: "Zoom Options",
                buttons: &["Reset", "Cancel", "Go"],
                expected_fragments: &[
                    "219.2943, -219.2943, 219.2943",
                    "0, 0, 0",
                    "Zoom: 44.0000",
                    "Buttons: Reset, Cancel, Go",
                ],
                prompt: None,
            },
            "Calibrate 1:1" => Self {
                title: "1:1 Control",
                buttons: &["Reset", "Calibrate"],
                expected_fragments: &[
                    "Title: 1:1 Control.",
                    "Reference Length: 100",
                    "Displayed Length 10.0000",
                    "Buttons: Reset, Calibrate",
                    "Measure the length of the displayed line and enter it into the Displayed Length field.",
                ],
                prompt: Some(
                    "Measure the length of the displayed line and enter it into the Displayed Length field.",
                ),
            },
            _ => return None,
        };
        Some(modal)
    }

    pub(super) fn verify_docstring(&self, doc: &str) {
        for fragment in self.expected_fragments {
            assert!(
                doc.contains(fragment),
                "modal '{}' expected docstring to contain {:?}, got:\n{}",
                self.title,
                fragment,
                doc
            );
        }
        assert!(!self.buttons.is_empty());
    }
}

pub(super) fn direct_start_prompt(tool_name: &str) -> Option<&'static str> {
    match tool_name {
        "New Camera" => Some("New camera (Camera#2) was created"),
        "Pick by Layer" => Some(
            "Use mouse to select surfaces, faces or shells to pick / unpick: [Left Toggle] [Middle Add] [Right Unpick]",
        ),
        "Pick Visible" => {
            Some("Use mouse to pick / unpick: [Left Toggle] [Middle Add] [Right Unpick]")
        }
        "Set Non Proportional View" => Some("Enter window SCALES (horiz, vert) (ABS)"),
        "Adjust Clipping Plane" => Some("Drag near/far clipping plane handles"),
        "Dolly" => Some("Drag mouse to dolly view"),
        "Track" => Some("Drag mouse to track view"),
        "Tumble" => Some("Drag mouse to tumble view"),
        _ => None,
    }
}
