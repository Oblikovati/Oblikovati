// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator, Fit Mesh Face, and Freeform tools (#4305).

mod fit_mesh_face_a;
mod fit_mesh_face_b;
mod form_shape;
mod freeform_box;
mod freeform_bridge_flatten_subdivide;
mod freeform_cylinder;
mod freeform_display;
mod freeform_edges_a;
mod freeform_edges_b;
mod freeform_edit_align;
mod freeform_match_edge;
mod freeform_modify_a;
mod freeform_modify_b;
mod freeform_plane;
mod freeform_quadball_torus_face;
mod freeform_sphere;
mod freeform_symmetry_mirror;
mod shape_generator_a;
mod shape_generator_b;
mod shape_generator_c;
mod shape_generator_output;

use super::patterns_work_group::ops::{model_tree, select_refs};
use crate::{wait::wait_for, world::BddWorld};
use oblikovati_api::wire::FreeformGetCageArgs;
use std::time::Duration;

/// OK of a panel returns before the body is in the part.
const BODY_TIME: Duration = Duration::from_secs(10);

/// The identity of the newest freeform body.
fn newest_form(world: &BddWorld) -> u64 {
    let mut kinds = Vec::new();
    let form = wait_for(BODY_TIME, || {
        let features = model_tree(world).features.unwrap_or_default();
        kinds = features.into_iter().map(|it| (it.id, it.kind)).collect();
        kinds
            .iter()
            .rev()
            .find(|it| has_cage(world, it))
            .map(|(id, _)| *id)
    });
    form.unwrap_or_else(|| panic!("expected a freeform body, got {kinds:?}"))
}

/// A freeform tool such as Bridge makes a feature of the kind surfacing, which can also be a body
/// without a control cage.
fn has_cage(world: &BddWorld, (id, kind): &(u64, String)) -> bool {
    let read = || {
        let client = world.client().expect("wire client");
        client.freeform().get_cage(&FreeformGetCageArgs { id: *id })
    };
    match kind.to_lowercase().as_str() {
        "surfacing" => read().is_ok(),
        kind => kind.starts_with("freeform"),
    }
}

/// Select parts of the newest freeform body, such as `edge/0`. An empty name selects the body.
fn select_on_form(world: &mut BddWorld, parts: &[&str]) {
    select_on_form_with(world, parts, &[]);
}

/// Select parts of the newest freeform body together with `others`, such as an origin plane.
/// The steps after it can then compare the form with the form before the tool.
fn select_on_form_with(world: &mut BddWorld, parts: &[&str], others: &[&str]) {
    form_shape::keep(world);
    let form = newest_form(world);
    let named = |part: &&str| match part.is_empty() {
        true => format!("freeform/{form}"),
        false => format!("freeform/{form}/{part}"),
    };
    let refs: Vec<String> = parts.iter().map(named).collect();
    let mut refs: Vec<&str> = refs.iter().map(String::as_str).collect();
    refs.extend_from_slice(others);
    select_refs(world, &refs);
}
