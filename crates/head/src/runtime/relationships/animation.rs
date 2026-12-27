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
        let mut pictures = approach_pictures();
        let rest = [values.linear[1], values.angular[1]];
        append_motion_pictures(&mut pictures, draft.kind, values, rest);
        pictures.push_back(Picture::At(rest));
        Self {
            pictures,
            values,
            waited: 0.0,
        }
    }
}

fn append_motion_pictures(
    pictures: &mut VecDeque<Picture>,
    kind: GuiConstraintKind,
    values: DraftValues,
    rest: [Option<f64>; 2],
) {
    let (turns, slides) = match kind {
        GuiConstraintKind::Joint(kind) => kind.motions(),
        _ => (false, false),
    };
    if turns {
        pictures.extend(path(values.angular, TAU, true).map(|t| Picture::At([rest[0], Some(t)])));
    }
    if slides {
        pictures.extend(
            path(values.linear, FREE_SLIDE, false).map(|s| Picture::At([Some(s), rest[1]])),
        );
    }
}

fn approach_pictures() -> VecDeque<Picture> {
    (0..APPROACH_PICTURES)
        .map(|i| Picture::Approach(1.0 - i as f64 / APPROACH_PICTURES as f64))
        .collect()
}

/// The positions between the limits, or from the present position as far as `free`. A motion goes
/// back to its start, but a full turn is there at its end.
fn path(
    [start, rest, end]: [Option<f64>; 3],
    free: f64,
    is_turn: bool,
) -> impl Iterator<Item = f64> {
    let (from, to) = path_bounds([start, rest, end], free);
    let closes = is_turn && start.is_none() && end.is_none();
    (0..=MOTION_PICTURES).map(move |index| {
        let part = index as f64 / MOTION_PICTURES as f64;
        let part = if closes {
            part
        } else {
            1.0 - (2.0 * part - 1.0).abs()
        };
        from + (to - from) * part
    })
}

fn path_bounds([start, rest, end]: [Option<f64>; 3], free: f64) -> (f64, f64) {
    let rest = rest.unwrap_or_default();
    match (start, end) {
        (Some(from), Some(to)) => (from, to),
        (Some(from), None) => (from, from + free),
        (None, Some(to)) => (to - free, to),
        (None, None) => (rest, rest + free),
    }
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
        let Some((picture, values)) = self.pop_due_animation_picture(seconds) else {
            return self.has_pending_animation();
        };
        if let Err(reason) = self.show_picture(picture, values) {
            self.solve_relationship_draft();
            self.status_message = format!("Animate: {reason}");
        }
        self.has_pending_animation()
    }

    fn pop_due_animation_picture(&mut self, seconds: f64) -> Option<(Picture, DraftValues)> {
        let front = self.workspace.active_document_id();
        let window = self
            .frame
            .relationship
            .as_mut()
            .filter(|w| w.assembly == front)?;
        let anim = &mut window.animation;
        anim.waited += seconds;
        if anim.waited < PICTURE_SECONDS {
            return None;
        }
        anim.waited = 0.0;
        Some((anim.pictures.pop_front()?, anim.values))
    }

    fn has_pending_animation(&self) -> bool {
        let front = self.workspace.active_document_id();
        self.frame
            .relationship
            .as_ref()
            .is_some_and(|w| w.assembly == front && !w.animation.pictures.is_empty())
    }

    fn show_picture(&mut self, picture: Picture, mut values: DraftValues) -> Result<(), String> {
        let (assembly, editing, draft) = self.animation_window_context()?;
        let before = match picture {
            Picture::Approach(part) => part,
            Picture::At([slide, turn]) => {
                (values.linear[1], values.angular[1]) = (slide, turn);
                0.0
            }
        };
        let lines = self.build_picture_segments(assembly, editing, &draft, &values, before)?;
        if let Some(window) = &mut self.frame.relationship {
            window.preview = lines;
        }
        Ok(())
    }

    fn animation_window_context(
        &self,
    ) -> Result<
        (
            oblikovati_foundation::DocumentId,
            Option<oblikovati_workspace::RelationshipKey>,
            GuiConstraintDraft,
        ),
        String,
    > {
        let shown = self
            .frame
            .relationship
            .as_ref()
            .and_then(|w| Some((w.assembly?, w.editing, w.draft.clone()?)));
        shown.ok_or_else(|| "expected an open joint window".into())
    }

    fn build_picture_segments(
        &mut self,
        assembly: oblikovati_foundation::DocumentId,
        editing: Option<oblikovati_workspace::RelationshipKey>,
        draft: &GuiConstraintDraft,
        values: &DraftValues,
        before: f64,
    ) -> Result<Segments, String> {
        let mut lines = Segments::new();
        for request in requests(draft, values)? {
            for (component, to) in self.solved_request(assembly, editing, request)?.moved {
                let from = self.placed_component(component)?.transform;
                lines.extend(self.moved_outline(component, &on_the_way(&from, to, before))?);
            }
        }
        Ok(lines)
    }
}

/// The place `to`, moved back to the place `from` by a part of the way.
fn on_the_way(from: &Matrix, mut to: Matrix, before: f64) -> Matrix {
    for cell in [3, 7, 11] {
        to.cells[cell] += (from.cells[cell] - to.cells[cell]) * before;
    }
    to
}
