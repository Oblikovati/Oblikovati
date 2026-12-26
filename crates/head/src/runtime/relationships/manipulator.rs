// SPDX-License-Identifier: GPL-2.0-only
//! The ring and the arrow at the origin of a joint that a window changes, and the value that the
//! user edits there (#4378). They are lines over the view; a value has its text beside it.

use super::{definition::value_text, window::RelationshipWindow};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_gui::{GuiCommandState, GuiConstraintDraft, GuiConstraintKind, GuiJointRange};
use oblikovati_workspace::DocumentFiles;
use std::f64::consts::TAU;

/// The place (cm), the axis of the motions, and the direction where the turn is zero.
pub(super) type JointFrame = [[f64; 3]; 3];

const TURN_COLOR: [f32; 4] = [0.80, 0.45, 1.0, 1.0];
const SLIDE_COLOR: [f32; 4] = [1.0, 0.40, 0.55, 1.0];
/// Sizes in pixels, thus the zoom does not change them.
const RING: f64 = 48.0;
const ARROW: f64 = 80.0;
const HEAD: f64 = 12.0;
const ARC: f64 = 62.0;
const BESIDE: f64 = 24.0;
/// The parts of a full circle.
const PARTS: f64 = 48.0;

/// The points (cm), the color, and the text at the first point.
type Stroke = (Vec<[f64; 3]>, [f32; 4], String);

/// The motions of the joint and the values that the view shows for them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Manipulator {
    pub(super) frame: Option<JointFrame>,
    /// The joint turns; the joint slides.
    pub(super) motions: (bool, bool),
    pub(super) turn: Option<f64>,
    pub(super) slide: Option<f64>,
    /// The text that the user changed last in Place Joint or Edit Joint; true for a turn.
    pub(super) edited: Option<(bool, String)>,
}

impl Manipulator {
    /// Remember which value of a motion is different in the new inputs.
    pub(super) fn follow(&mut self, old: &GuiConstraintDraft, new: &GuiConstraintDraft) {
        let turn = changed_text(&old.joint.angular, &new.joint.angular);
        let slide = changed_text(&old.joint.linear, &new.joint.linear);
        let edited = turn.map(|text| (true, text));
        if let Some(edited) = edited.or(slide.map(|text| (false, text))) {
            self.edited = Some(edited);
        }
    }

    /// `unit` is the size of a pixel at the origin of the joint.
    fn strokes(&self, unit: f64) -> Vec<Stroke> {
        let Some(frame) = &self.frame else {
            return Vec::new();
        };
        let (turns, slides) = self.motions;
        let mut strokes = Vec::new();
        if turns {
            strokes.push((arc(frame, RING * unit, TAU), TURN_COLOR, String::new()));
        }
        if slides {
            strokes.extend(arrow(frame, unit));
        }
        if let Some(angle) = self.turn.filter(|_| turns) {
            strokes.extend(angle_annotation(frame, unit, angle));
        }
        if let Some(length) = self.slide.filter(|_| slides) {
            strokes.extend(length_annotation(frame, unit, length));
        }
        strokes
    }
}

fn changed_text(old: &GuiJointRange, new: &GuiJointRange) -> Option<String> {
    let texts = |range: &GuiJointRange| {
        let current = Some(range.current.clone());
        [range.start.clone(), current, range.end.clone()]
    };
    let mut pairs = texts(old).into_iter().zip(texts(new));
    pairs.find_map(|(old, new)| new.filter(|new| old.as_ref() != Some(new)))
}

/// A point beside the axis: `radius` away from it, turned by `angle` from the zero direction.
fn around([at, along, across]: &JointFrame, radius: f64, angle: f64) -> [f64; 3] {
    let beside = Vec3::cross(*along, *across);
    let first = Vec3::scale(*across, radius * angle.cos());
    Vec3::add(
        *at,
        Vec3::add(first, Vec3::scale(beside, radius * angle.sin())),
    )
}

fn arc(frame: &JointFrame, radius: f64, angle: f64) -> Vec<[f64; 3]> {
    let count = (angle.abs() / TAU * PARTS).ceil().max(1.0) as usize;
    let part = |index: usize| angle * index as f64 / count as f64;
    (0..=count)
        .map(|index| around(frame, radius, part(index)))
        .collect()
}

fn arrow(frame: &JointFrame, unit: f64) -> [Stroke; 2] {
    let [at, along, across] = frame;
    let up = |length: f64| Vec3::add(*at, Vec3::scale(*along, length * unit));
    let side = |way: f64| Vec3::add(up(ARROW - HEAD), Vec3::scale(*across, way * unit));
    let head = vec![side(HEAD * 0.5), up(ARROW), side(-HEAD * 0.5)];
    [vec![*at, up(ARROW)], head].map(|points| (points, SLIDE_COLOR, String::new()))
}

/// The two legs and the arc of the angle, and its value at the middle of the arc.
fn angle_annotation(frame: &JointFrame, unit: f64, angle: f64) -> [Stroke; 2] {
    let mut points = vec![frame[0]];
    points.extend(arc(frame, ARC * unit, angle));
    points.push(frame[0]);
    let middle = around(frame, ARC * unit, angle * 0.5);
    let text = value_text(angle, "deg");
    [
        (points, TURN_COLOR, String::new()),
        (vec![middle], TURN_COLOR, text),
    ]
}

/// A line as long as the slide beside the axis, and its value at the middle.
fn length_annotation(frame: &JointFrame, unit: f64, length: f64) -> [Stroke; 2] {
    let [at, along, _] = frame;
    let end = Vec3::add(*at, Vec3::scale(*along, length));
    let side = |from: [f64; 3]| {
        let beside = Vec3::sub(around(frame, BESIDE * unit, TAU * 0.5), *at);
        Vec3::add(from, beside)
    };
    let middle = Vec3::lerp(side(*at), side(end), 0.5);
    let text = value_text(length, "mm");
    [
        (
            vec![*at, side(*at), side(end), end],
            SLIDE_COLOR,
            String::new(),
        ),
        (vec![middle], SLIDE_COLOR, text),
    ]
}

impl RelationshipWindow {
    /// The inputs with two origins have a manipulator. A refused input keeps the last frame.
    pub(super) fn keep_manipulator(&mut self, frame: Option<JointFrame>) {
        let Some(draft) = &self.draft else {
            return;
        };
        let is_placed = draft.sides[..2].iter().all(|sides| !sides.is_empty());
        let manipulator = &mut self.manipulator;
        manipulator.motions = match draft.kind {
            GuiConstraintKind::Joint(kind) if is_placed => kind.motions(),
            _ => (false, false),
        };
        if frame.is_some() {
            manipulator.frame = frame;
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The value of the text that the user changed last; a wrong text keeps the value before it.
    pub(super) fn read_edited_value(&self, assembly: DocumentId, own: &mut Manipulator) {
        let Some((is_turn, text)) = own.edited.take() else {
            return;
        };
        let unit = if is_turn { "deg" } else { "mm" };
        if let Ok(value) = self.workspace.assembly_quantity(assembly, &text, unit) {
            (own.turn, own.slide) = match is_turn {
                true => (Some(value), None),
                false => (None, Some(value)),
            };
        }
    }

    pub(super) fn draw_manipulator(&self, commands: &mut GuiCommandState, own: &Manipulator) {
        let (Some([at, ..]), Ok(scale)) = (own.frame, self.pixel_scale()) else {
            return;
        };
        let extent = self.frame.pick.extent.unwrap_or_default();
        let pixel = |at: &[f64; 3]| self.current_camera.model_pixel(*at, extent).ok().flatten();
        for (points, color, text) in own.strokes(scale.at(at)) {
            // A line that goes behind the viewer has no correct picture.
            let pixels: Option<Vec<_>> = points.iter().map(pixel).collect();
            commands
                .gizmo_lines
                .extend(pixels.map(|pixels| (pixels, color, text)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: JointFrame = [[1.0, 2.0, 3.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];

    fn is_near(a: [f64; 3], b: [f64; 3]) -> bool {
        Vec3::dist(a, b) < 1e-9
    }

    #[test]
    fn the_arc_goes_from_zero_to_the_angle_about_the_axis() {
        let own = Manipulator {
            frame: Some(FRAME),
            motions: (true, false),
            turn: Some(-TAU / 4.0),
            slide: Some(9.0),
            ..Default::default()
        };
        let strokes = own.strokes(0.01);
        assert_eq!(strokes.len(), 3, "a ring, an angle, its text: {strokes:?}");
        let (points, ..) = &strokes[1];
        let ends = [points[1], points[points.len() - 2]];
        assert!(is_near(ends[0], [1.0 + 0.62, 2.0, 3.0]), "{ends:?}");
        assert!(is_near(ends[1], [1.0, 2.0 - 0.62, 3.0]), "{ends:?}");
        assert_eq!(strokes[2].2, "-90.000 deg");
    }

    #[test]
    fn the_length_is_along_the_axis_in_the_size_of_the_model() {
        let own = Manipulator {
            frame: Some(FRAME),
            motions: (false, true),
            slide: Some(0.5),
            ..Default::default()
        };
        let strokes = own.strokes(0.01);
        let (points, _, text) = &strokes[strokes.len() - 2];
        assert!(is_near(Vec3::sub(points[3], points[0]), [0.0, 0.0, 0.5]));
        assert!(text.is_empty());
        assert_eq!(strokes[strokes.len() - 1].2, "5.000 mm");
    }

    #[test]
    fn only_a_changed_text_is_the_edited_value() {
        let old = GuiConstraintDraft::default();
        let mut new = old.clone();
        new.name = "Hinge".into();
        let mut own = Manipulator::default();
        own.follow(&old, &new);
        assert_eq!(own.edited, None);
        new.joint.linear.end = Some("5 mm".into());
        own.follow(&old, &new);
        assert_eq!(own.edited, Some((false, "5 mm".into())));
    }
}
