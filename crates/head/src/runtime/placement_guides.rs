// SPDX-License-Identifier: GPL-2.0-only
//! The triad, the plane markers, and the Ortho guide lines of the 3D Line and 3D Arc commands
//! (#4430).
//!
//! They show where the next free point goes. Shift+Space selects the plane of that point, and
//! Ctrl+R shows or hides the guide lines.

use super::{DesktopRuntime, work_overlay::WorkOverlay};
use oblikovati_api::types::Rgba;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};
use oblikovati_workspace::DocumentFiles;

/// The sizes are parts of the view height, thus they are constant on the screen.
const ARM: f64 = 0.1;
const MARKER: [f64; 2] = [0.02, 0.06];
/// The guide lines go out of the view also when the origin is at its edge.
const GUIDE_LINE: f64 = 4.0;

const TRIAD_WIDTH: f32 = 2.0;
const GUIDE_WIDTH: f32 = 1.0;
/// X is red, Y is green, and Z is blue, as in the view triad.
const AXIS_COLORS: [Rgba; 3] = [
    rgba([0.92, 0.25, 0.25], 1.0),
    rgba([0.25, 0.85, 0.35], 1.0),
    rgba([0.28, 0.56, 0.96], 1.0),
];
const GUIDE_COLOR: Rgba = rgba([0.62, 0.66, 0.72], 1.0);
const MARKER_COLOR: Rgba = rgba([0.35, 0.55, 0.9], 0.45);
/// The marker of the plane that the user selected.
const ACTIVE_COLOR: Rgba = rgba([1.0, 0.72, 0.05], 0.85);

const fn rgba([r, g, b]: [f32; 3], a: f32) -> Rgba {
    Rgba { r, g, b, a }
}

/// The plane of the next free point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GuidePlane {
    /// The principal plane that is nearest to a right angle to the view.
    #[default]
    FacingView,
    Xy,
    Yz,
    Xz,
}

impl GuidePlane {
    const fn next(self) -> Self {
        match self {
            Self::FacingView => Self::Xy,
            Self::Xy => Self::Yz,
            Self::Yz => Self::Xz,
            Self::Xz => Self::FacingView,
        }
    }

    /// The number of the axis that is normal to the plane. The view has it for `FacingView`.
    const fn normal(self) -> Option<usize> {
        match self {
            Self::FacingView => None,
            Self::Xy => Some(2),
            Self::Yz => Some(0),
            Self::Xz => Some(1),
        }
    }
}

/// The choices of the user for the guides. The plane is for one use of the command.
#[derive(Default)]
pub(super) struct PlacementGuides {
    plane: GuidePlane,
    lines_hidden: bool,
}

/// What the view shows of the guides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ShownGuides {
    origin: [f64; 3],
    /// The selected plane, by its normal axis.
    active: Option<usize>,
    /// The plane of the guide lines, by its normal axis. `None` when they are hidden.
    lines: Option<usize>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    fn has_placement_guides(&self) -> bool {
        matches!(
            self.sketch3d_panels.active_panel(),
            Some(Sketch3DPanelKind::Line | Sketch3DPanelKind::Arc)
        )
    }

    /// Run a command of the guides; false for each other command.
    pub(super) fn change_placement_guides(&mut self, command: &str) -> bool {
        let guides = &mut self.frame.placement_guides;
        match command {
            "Sketch3D.SwitchPlane" => guides.plane = guides.plane.next(),
            "Sketch3D.OrthoMode" => guides.lines_hidden = !guides.lines_hidden,
            _ => return false,
        }
        self.frame.scene_dirty = true;
        true
    }

    /// Each start of a command has the plane that faces the view.
    pub(super) fn reset_guide_plane(&mut self) {
        self.frame.placement_guides.plane = GuidePlane::FacingView;
    }

    /// The normal axis of the plane that the user selected for the active command.
    pub(super) fn selected_guide_plane(&self) -> Option<usize> {
        let normal = self.frame.placement_guides.plane.normal();
        normal.filter(|_| self.has_placement_guides())
    }

    /// The guides are at the last point, because the next free point is on a plane through it.
    pub(super) fn shown_guides(&self) -> Option<ShownGuides> {
        if !self.has_placement_guides() {
            return None;
        }
        let last = self.sketch3d_panels.selector_picks("points").last();
        let active = self.selected_guide_plane();
        let lines = active.unwrap_or_else(|| self.facing_axis());
        Some(ShownGuides {
            origin: last.map_or([0.0; 3], |(at, _)| *at),
            active,
            lines: (!self.frame.placement_guides.lines_hidden).then_some(lines),
        })
    }

    /// The axis that is nearest to the direction of the view.
    fn facing_axis(&self) -> usize {
        let camera = &self.current_camera;
        let along = |axis: usize| (camera.target[axis] - camera.eye[axis]).abs();
        let nearest = (0..3).max_by(|a, b| along(*a).total_cmp(&along(*b)));
        nearest.unwrap_or(2)
    }
}

impl ShownGuides {
    /// Add the guides to the overlay of a view with this height.
    pub(super) fn add_to(&self, overlay: &mut WorkOverlay, view_height: f64) {
        for normal in 0..3 {
            overlay.planes.push(self.marker(normal, view_height));
        }
        for (axis, color) in AXIS_COLORS.iter().enumerate() {
            overlay.lines.push(ViewportDatumAxis {
                endpoints: self.segment(axis, view_height * ARM),
                color: color.clone(),
                width: TRIAD_WIDTH,
                // The view draws a line that is not selected with dashes.
                selected: self.lines.is_some(),
                over_faces: false,
            });
        }
        let Some(normal) = self.lines else { return };
        let in_plane = (0..3).filter(|axis| *axis != normal);
        let lines = in_plane.map(|axis| self.segment(axis, view_height * GUIDE_LINE));
        overlay.lines.extend(lines.map(guide_line));
    }

    fn segment(&self, axis: usize, half: f64) -> [[f64; 3]; 2] {
        [-half, half].map(|by| {
            let mut end = self.origin;
            end[axis] += by;
            end
        })
    }

    /// A square between the two axes of the plane.
    fn marker_corners(&self, normal: usize, view_height: f64) -> [[f64; 3]; 4] {
        let (a, b) = ((normal + 1) % 3, (normal + 2) % 3);
        let [near, far] = MARKER.map(|part| part * view_height);
        [[near, near], [far, near], [far, far], [near, far]].map(|[u, v]| {
            let mut corner = self.origin;
            corner[a] += u;
            corner[b] += v;
            corner
        })
    }

    fn marker(&self, normal: usize, view_height: f64) -> ViewportDatumPlane {
        let fill = match self.active == Some(normal) {
            true => ACTIVE_COLOR,
            false => MARKER_COLOR,
        };
        let border = Rgba {
            a: 1.0,
            ..fill.clone()
        };
        ViewportDatumPlane {
            corners: self.marker_corners(normal, view_height),
            fill,
            border,
        }
    }
}

fn guide_line(endpoints: [[f64; 3]; 2]) -> ViewportDatumAxis {
    ViewportDatumAxis {
        endpoints,
        color: GUIDE_COLOR,
        width: GUIDE_WIDTH,
        selected: true,
        over_faces: false,
    }
}
