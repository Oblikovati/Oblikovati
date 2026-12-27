// SPDX-License-Identifier: GPL-2.0-only
//! Animate in Place Joint and Edit Joint: the outline of the moved component goes into its
//! connected place and shows the free motions of the joint. The assembly does not change (#4378).

use super::{
    definition::{DraftValues, requests},
    window::Segments,
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::types::Matrix;
use oblikovati_gui::{GuiConstraintDraft, GuiConstraintKind};
use oblikovati_workspace::DocumentFiles;
use std::{collections::VecDeque, f64::consts::TAU};

/// The time of one picture.
const PICTURE_SECONDS: f64 = 0.05;
const APPROACH_PICTURES: usize = 8;
const MOTION_PICTURES: usize = 12;
/// How far (cm) a slide without limits goes.
const FREE_SLIDE: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Picture {
    /// The component is this part of the way before its connected place.
    Approach(f64),
    /// The slide and the turn of the joint.
    At([Option<f64>; 2]),
}

/// The pictures that the window still has to show.
#[derive(Default)]
pub(super) struct Animation {
    pictures: VecDeque<Picture>,
    values: DraftValues,
    waited: f64,
}

impl Animation {
    /// The approach, each free motion, and the position in which the joint rests.
    fn of(draft: &GuiConstraintDraft, values: DraftValues) -> Self {
        let part = |index: usize| 1.0 - index as f64 / APPROACH_PICTURES as f64;
        let mut pictures: VecDeque<_> = (0..APPROACH_PICTURES)
            .map(|index| Picture::Approach(part(index)))
            .collect();
        let (turns, slides) = match draft.kind {
            GuiConstraintKind::Joint(kind) => kind.motions(),
            _ => (false, false),
        };
        let rest = [values.linear[1], values.angular[1]];
        if turns {
            let path = path(values.angular, TAU, true);
            pictures.extend(path.map(|turn| Picture::At([rest[0], Some(turn)])));
        }
        if slides {
            let path = path(values.linear, FREE_SLIDE, false);
            pictures.extend(path.map(|slide| Picture::At([Some(slide), rest[1]])));
        }
        pictures.push_back(Picture::At(rest));
        Self {
            pictures,
            values,
            waited: 0.0,
        }
    }
}

/// The positions between the limits, or from the present position as far as `free`. A motion goes
/// back to its start, but a full turn is there at its end.
fn path(
    [start, rest, end]: [Option<f64>; 3],
    free: f64,
    is_turn: bool,
) -> impl Iterator<Item = f64> {
    let rest = rest.unwrap_or_default();
    let (from, to) = match (start, end) {
        (Some(from), Some(to)) => (from, to),
        (Some(from), None) => (from, from + free),
        (None, Some(to)) => (to - free, to),
        (None, None) => (rest, rest + free),
    };
    let closes = is_turn && start.is_none() && end.is_none();
    (0..=MOTION_PICTURES).map(move |index| {
        let part = index as f64 / MOTION_PICTURES as f64;
        let part = match closes {
            true => part,
            false => 1.0 - (2.0 * part - 1.0).abs(),
        };
        from + (to - from) * part
    })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The Animate button.
    pub(super) fn animate_joint(&mut self) -> Result<(), String> {
        let window = self.frame.relationship.as_ref();
        let window = window.filter(|window| !window.changes.is_empty());
        let shown = window.and_then(|window| Some((window.assembly?, window.draft.clone()?)));
        let (assembly, draft) = shown.ok_or("Animate: expected a joint with two origins")?;
        let values = self.draft_values(assembly, &draft)?;
        if let Some(window) = &mut self.frame.relationship {
            window.animation = Animation::of(&draft, values);
        }
        Ok(())
    }

    /// Automatic Playing: a selection that completes the joint starts its animation.
    pub(super) fn animate_alone(&mut self) {
        let draft = self.relationship_draft();
        let is_wanted = draft.is_some_and(|draft| {
            let is_joint = matches!(draft.kind, GuiConstraintKind::Joint(_));
            is_joint && draft.preview && !draft.joint.plays_by_hand
        });
        if is_wanted {
            // Without a second origin there is nothing to show yet.
            let _ = self.animate_joint();
        }
    }

    /// Show the next picture when its time has come; true while the animation plays.
    pub(super) fn advance_animation(&mut self, seconds: f64) -> bool {
        // The components of another document in front have other numbers.
        let front = self.workspace.active_document_id();
        let window = self.frame.relationship.as_mut();
        let Some(window) = window.filter(|window| window.assembly == front) else {
            return false;
        };
        let animation = &mut window.animation;
        animation.waited += seconds;
        if animation.waited < PICTURE_SECONDS {
            return !animation.pictures.is_empty();
        }
        animation.waited = 0.0;
        let Some(picture) = animation.pictures.pop_front() else {
            return false;
        };
        let values = animation.values;
        if let Err(reason) = self.show_picture(picture, values) {
            // The window goes back to the connected place, and the user sees the cause.
            self.solve_relationship_draft();
            self.status_message = format!("Animate: {reason}");
        }
        let window = self.frame.relationship.as_ref();
        window.is_some_and(|window| !window.animation.pictures.is_empty())
    }

    fn show_picture(&mut self, picture: Picture, mut values: DraftValues) -> Result<(), String> {
        let window = self.frame.relationship.as_ref();
        let shown = window.and_then(|window| {
            let draft = window.draft.clone()?;
            Some((window.assembly?, window.editing, draft))
        });
        let (assembly, editing, draft) = shown.ok_or("expected an open joint window")?;
        let mut before = 0.0;
        match picture {
            Picture::Approach(part) => before = part,
            Picture::At([slide, turn]) => (values.linear[1], values.angular[1]) = (slide, turn),
        }
        let mut lines = Segments::new();
        for request in requests(&draft, &values)? {
            let solved = self.solved_request(assembly, editing, request)?;
            for (component, to) in solved.moved {
                let from = self.placed_component(component)?.transform;
                lines.extend(self.moved_outline(component, &on_the_way(&from, to, before))?);
            }
        }
        if let Some(window) = &mut self.frame.relationship {
            window.preview = lines;
        }
        Ok(())
    }
}

/// The place `to`, moved back to the place `from` by a part of the way.
fn on_the_way(from: &Matrix, mut to: Matrix, before: f64) -> Matrix {
    for cell in [3, 7, 11] {
        to.cells[cell] += (from.cells[cell] - to.cells[cell]) * before;
    }
    to
}
