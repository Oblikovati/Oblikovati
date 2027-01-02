// SPDX-License-Identifier: GPL-2.0-only
//! Reverse Curve: a click on a curve shows its direction, and a click on the arrow reverses it
//! (#4405).
use super::{BodyInfo, CurveWork, DesktopRuntime, counted, edges_of, evaluated_front, is_curve};
use crate::runtime::distance_handles::arrow_head;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;
use serde_json::json;

const KIND_EDIT_CURVE: &str = "editCurve";
const COLOR: [f32; 4] = [1.0, 0.75, 0.2, 1.0];
/// The length of the arrow on the screen, and how far from it a click still takes it.
const ARROW_PIXELS: f64 = 60.0;
const REACH_PIXELS: f64 = 8.0;
/// A step along the curve that shows the direction on the screen, in cm.
const STEP_CM: f64 = 0.5;

/// The edge that the user examines, with its middle and its direction there.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ShownDirection {
    edge: String,
    is_curve: bool,
    pub(super) place: [[f64; 3]; 2],
}

fn distance_to_part([from, to]: [[i32; 2]; 2], pixel: [i32; 2]) -> f64 {
    let sub = |a: [i32; 2], b: [i32; 2]| [0, 1].map(|i| f64::from(a[i] - b[i]));
    let (along, away) = (sub(to, from), sub(pixel, from));
    let length = (along[0].powi(2) + along[1].powi(2)).max(1.0);
    let part = ((away[0] * along[0] + away[1] * along[1]) / length).clamp(0.0, 1.0);
    (away[0] - part * along[0]).hypot(away[1] - part * along[1])
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Reverse all curves as one undo step.
    pub(super) fn reverse_curves(&mut self, picked: &[BodyInfo]) -> Result<String, String> {
        let edges: Vec<&String> = picked.iter().flat_map(edges_of).collect();
        self.in_one_step(CurveWork::Reverse.name(), |rt| {
            let mut edges = edges.iter();
            edges.try_for_each(|edge| rt.reverse_edge(edge).map(drop))
        })?;
        Ok(format!("{} reversed", counted(edges.len(), "curve")))
    }

    fn reverse_edge(&mut self, edge: &str) -> Result<u64, String> {
        let curve = json!({ "referenceKey": edge });
        let args = json!({ "curve": curve, "operation": "reverse" });
        self.add_curve_feature(KIND_EDIT_CURVE, &args)
    }

    pub(super) fn reverse_at(&mut self, pixel: [i32; 2]) -> Result<(), String> {
        let shown = self.frame.curve_tools.shown.clone();
        let arrow = shown.as_ref().and_then(|shown| self.direction_arrow(shown));
        if let (Some(shown), Some(arrow)) = (shown, arrow)
            && distance_to_part(arrow, pixel) <= REACH_PIXELS
        {
            return self.reverse_shown(&shown);
        }
        let Some((item, body)) = self.edge_item_at(pixel)? else {
            self.frame.curve_tools.shown = None;
            return Err(CurveWork::Reverse.texts()[2].into());
        };
        let edge = edges_of(&body)
            .iter()
            .find(|key| item.contains(key.as_str()));
        let edge = edge.ok_or_else(|| format!("{item}: expected an edge with a key"))?;
        self.show_direction(edge, is_curve(&body))
    }

    fn show_direction(&mut self, edge: &str, is_curve: bool) -> Result<(), String> {
        let place = evaluated_front!(self)?.edge_direction(edge);
        let place = place.ok_or("expected an edge with a direction")?;
        self.frame.curve_tools.shown = Some(ShownDirection {
            edge: edge.into(),
            is_curve,
            place,
        });
        let name = CurveWork::Reverse.name();
        self.status_message = format!("{name}: Click the arrow to reverse the curve");
        Ok(())
    }

    /// The arrow stays at the curve, and it has the new direction.
    fn reverse_shown(&mut self, shown: &ShownDirection) -> Result<(), String> {
        if !shown.is_curve {
            return Err("use reverse-surface-uv for an edge of a surface".into());
        }
        let made = self.reverse_edge(&shown.edge)?;
        self.sync_display_from_workspace()?;
        let bodies = self.listed_bodies()?;
        let body = bodies.iter().find(|body| body.feature_id == made);
        let edge = body.and_then(|body| edges_of(body).first());
        let edge = edge.ok_or_else(|| format!("feature {made}: expected a reversed curve"))?;
        self.show_direction(edge, true)
    }

    /// The base and the tip in pixels; none when the curve goes along the view.
    fn direction_arrow(&self, shown: &ShownDirection) -> Option<[[i32; 2]; 2]> {
        let [middle, along] = shown.place;
        let next = [0, 1, 2].map(|axis| middle[axis] + along[axis] * STEP_CM);
        let [base, next] = [self.badge_pixel(middle)?, self.badge_pixel(next)?];
        let way = [0, 1].map(|axis| f64::from(next[axis] - base[axis]));
        let length = way[0].hypot(way[1]);
        let tip =
            [0, 1].map(|axis| base[axis] + (way[axis] / length * ARROW_PIXELS).round() as i32);
        (length > 0.0).then_some([base, tip])
    }

    pub(super) fn show_curve_direction(&self, commands: &mut GuiCommandState) {
        let shown = self.frame.curve_tools.shown.as_ref();
        let Some([base, tip]) = shown.and_then(|shown| self.direction_arrow(shown)) else {
            return;
        };
        let lines = [Some(vec![tip, base]), arrow_head(tip, base)];
        let lines = lines.into_iter().flatten();
        commands
            .gizmo_lines
            .extend(lines.map(|line| (line, COLOR, String::new())));
    }
}

#[cfg(test)]
#[path = "reverse_tests.rs"]
mod tests;
