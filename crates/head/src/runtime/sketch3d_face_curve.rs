// SPDX-License-Identifier: GPL-2.0-only
//! The clicks of 3D Sketch -> Curve on Face: the first click gives the face and the first point,
//! and a double-click gives the last point and makes the curve (#4430).

use super::super::DesktopRuntime;
use oblikovati_gui::{GuiSheetNotice, Sketch3DPanelKind};
use oblikovati_workspace::DocumentFiles;
use std::time::{Duration, Instant};

const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(500);
/// The pointer can move a small distance between the two presses, in pixels.
const DOUBLE_CLICK_REACH: i32 = 4;

const EQUAL_POINTS: &str = "Failed to create a spline because two adjoining points were the same";

/// The last press of the button, until a second press makes it a double-click.
#[derive(Default)]
pub(in crate::runtime) struct LastPress(Option<(Instant, [i32; 2])>);

impl LastPress {
    /// Whether a press at `position` is the second one of a double-click.
    fn is_doubled_by(&mut self, now: Instant, position: [i32; 2]) -> bool {
        let is_double = self.0.take().is_some_and(|(before, at)| {
            let is_near = |axis: usize| (position[axis] - at[axis]).abs() <= DOUBLE_CLICK_REACH;
            now.duration_since(before) <= DOUBLE_CLICK_TIME && is_near(0) && is_near(1)
        });
        if !is_double {
            self.0 = Some((now, position));
        }
        is_double
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Make the curve on the second press of a double-click; false for each other press. The first
    /// press gave the last point, thus the second one gives no point.
    pub(super) fn end_face_curve_at(&mut self, position: [i32; 2]) -> bool {
        let last = &mut self.frame.spatial_tools.face_curve_press;
        if !last.is_doubled_by(Instant::now(), position) {
            return false;
        }
        if self.sketch3d_panels.selector_picks("points").len() >= 2 {
            drop(self.commit_sketch3d_panel(true));
        }
        true
    }

    /// Tell in a window that two points in sequence are equal, and start again at the first point.
    /// False for each other cause.
    pub(in crate::runtime) fn refuses_equal_face_points(
        &mut self,
        kind: Sketch3DPanelKind,
        cause: &str,
    ) -> bool {
        // The commit puts its own words around the cause.
        if kind != Sketch3DPanelKind::CurveOnFace || !cause.contains(EQUAL_POINTS) {
            return false;
        }
        self.start_face_curve_again(kind);
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Create Curve on Face",
            text: EQUAL_POINTS.into(),
            answer: "Cancel",
        });
        self.frame.scene_dirty = true;
        true
    }

    fn start_face_curve_again(&mut self, kind: Sketch3DPanelKind) {
        // The refused points must not stay, or the next curve has them as its first points.
        drop(self.sketch3d_panels.commit(true));
        self.reset_sketch3d_panel_selectors();
        self.status_message = kind.prompt().into();
        self.workspace.set_status_text(kind.prompt());
    }

    /// The click that selected the face is also the first point of the curve.
    pub(super) fn start_face_curve_at(
        &mut self,
        kind: Sketch3DPanelKind,
        field: &str,
        position: [i32; 2],
    ) -> Result<(), String> {
        let is_first = kind == Sketch3DPanelKind::CurveOnFace
            && field == "face"
            && self.sketch3d_panels.selector_picks("points").is_empty();
        if !is_first {
            return Ok(());
        }
        let (item, at) = self.point_on_selected_face(position)?;
        self.handle_sketch3d_viewport_pick(&item, at);
        Ok(())
    }
}

/// The parameters of the fit points on the face. Two equal points in sequence have no direction
/// between them, thus they make no curve.
///
/// # Example
/// `face_curve_parameters(picks.for_selector("points"))`
pub(in crate::runtime) fn face_curve_parameters(
    picks: &[([f64; 3], String)],
) -> Result<Vec<f64>, String> {
    if picks.len() < 2 {
        return Err(format!(
            "Curve on Face: expected >= 2 fit-point picks, got {}",
            picks.len()
        ));
    }
    let fits: Result<Vec<_>, _> = picks
        .iter()
        .map(|(_, item)| face_parameters(item))
        .collect();
    let fits = fits?;
    if fits.array_windows().any(|[a, b]| a == b) {
        return Err(EQUAL_POINTS.into());
    }
    Ok(fits.concat())
}

/// Read the `uv:<u>,<v>` of a click on the target face.
fn face_parameters(item: &str) -> Result<[f64; 2], String> {
    let text = item
        .strip_prefix("uv:")
        .and_then(|pair| pair.split_once(','));
    let numbers = text.and_then(|(u, v)| Some([u.parse().ok()?, v.parse().ok()?]));
    numbers.ok_or_else(|| {
        format!("Curve on Face: invalid fit point {item:?} (expected \"uv:<u>,<v>\")")
    })
}

#[cfg(test)]
#[path = "tests/sketch3d_face_curve_tests.rs"]
mod tests;
