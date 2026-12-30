// SPDX-License-Identifier: GPL-2.0-only
//! The shape of a freeform body before and after a tool. A text on the screen does not show that a
//! tool changed the form, thus the steps compare the control cages (#4405).

use super::{BODY_TIME, newest_form};
use crate::{steps::part::patterns_work_group::ops::body_count, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::{FreeformGetCageArgs, FreeformGetCageResult};
use std::path::PathBuf;

/// The control cage of the newest form, and the number of bodies in the part.
#[derive(Debug)]
pub(super) struct FormShape {
    pub(super) cage: FreeformGetCageResult,
    pub(super) bodies: usize,
}

impl FormShape {
    pub(super) fn read(world: &BddWorld) -> Self {
        let id = newest_form(world);
        let client = world.client().expect("wire client");
        let cage = client.freeform().get_cage(&FreeformGetCageArgs { id });
        Self {
            cage: cage.unwrap_or_else(|cause| panic!("freeform.getCage({id}): {cause}")),
            bodies: body_count(world),
        }
    }

    pub(super) fn faces(&self) -> usize {
        self.cage.faces.as_ref().map_or(0, Vec::len)
    }

    /// A tool that adds a feature gives the form a new number, and that is no change of its shape.
    fn has_same_shape(&self, other: &Self) -> bool {
        let shape = |form: &Self| {
            let cage = &form.cage;
            serde_json::json!([
                cage.level,
                cage.vertices,
                cage.faces,
                cage.creased_edges,
                form.bodies
            ])
        };
        shape(self) == shape(other)
    }

    fn as_text(&self) -> String {
        serde_json::json!([self.cage, self.bodies]).to_string()
    }

    fn from_text(text: &str) -> Self {
        let (cage, bodies) = serde_json::from_str(text).expect("the kept form");
        Self { cage, bodies }
    }
}

fn kept_file(world: &mut BddWorld) -> PathBuf {
    let scratch = world.ensure_scratch_dir().expect("scenario directory");
    scratch.join("form-before-tool.json")
}

/// Keep the form as it is before the tool changes it.
///
/// # Example
/// `form_shape::keep(world)`
pub(super) fn keep(world: &mut BddWorld) {
    let text = FormShape::read(world).as_text();
    std::fs::write(kept_file(world), text).expect("keep the form");
}

/// Whether a step of this scenario kept a form.
pub(super) fn is_kept(world: &mut BddWorld) -> bool {
    kept_file(world).exists()
}

/// Wait until `accept` takes the forms before and after the tool. `expected` tells what it wants.
///
/// # Example
/// `form_shape::becomes(world, "more faces", |old, new| new.faces() > old.faces())`
pub(super) fn becomes(
    world: &mut BddWorld,
    expected: &str,
    accept: impl Fn(&FormShape, &FormShape) -> bool,
) {
    let text = std::fs::read_to_string(kept_file(world)).expect("a form that a step kept");
    let before = FormShape::from_text(&text);
    let mut last = None;
    let found = wait_for(BODY_TIME, || {
        let now = FormShape::read(world);
        let is_right = accept(&before, &now);
        last = Some(now);
        is_right.then_some(())
    });
    assert!(
        found.is_some(),
        "form: expected {expected}; before {before:?}, now {last:?}"
    );
}

/// The tool changed the form.
///
/// # Example
/// `form_shape::changed(world)`
pub(super) fn changed(world: &mut BddWorld) {
    becomes(world, "another cage", |old, new| !old.has_same_shape(new));
}

/// The form is as it was before the tool.
///
/// # Example
/// `form_shape::unchanged(world)`
pub(super) fn unchanged(world: &mut BddWorld) {
    becomes(world, "the same cage", |old, new| {
        old.as_text() == new.as_text()
    });
}
