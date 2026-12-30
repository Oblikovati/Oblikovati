// SPDX-License-Identifier: GPL-2.0-only
//! Shared public-wire base-view creation for the Drawing BDD suites (#4301).
//!
//! Each feature folder used to carry its own copy of the `drawingViews.addBase` call;
//! they differ only in the arguments, so the call and the post-add refresh live here.

use crate::{
    steps::drawing::helpers::{record_wire, refresh_drawing_state},
    world::BddWorld,
};
use oblikovati_api::wire::AddBaseViewArgs;

/// Add a base view through `drawingViews.addBase`, refresh the cached drawing state, and
/// return the name the host gave the new view.
pub(crate) fn add_base_view(world: &mut BddWorld, args: &AddBaseViewArgs) -> String {
    record_wire(world, "drawingViews.addBase");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(args)
        .unwrap_or_else(|e| panic!("drawingViews.addBase(name {:?}): {e}", args.name));
    refresh_drawing_state(world);
    added.view.name
}

/// Make `name` the selected view of later steps and return it.
pub(crate) fn select_added_view(world: &mut BddWorld, name: String) -> String {
    world.drawing.selected_view = Some(name.clone());
    name
}
