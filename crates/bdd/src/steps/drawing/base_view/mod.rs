// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/base-view/base-view.feature` (#4301, #4434).

mod edit_steps;
mod label_steps;
mod steps;

use crate::{
    steps::drawing::{
        helpers::list_views,
        view_ui::{browser_row, open_view, view_of_kind},
    },
    world::BddWorld,
};
use oblikovati_api::wire::DrawingViewInfo;

/// The difference that a position can have because the screen has whole pixels.
const PIXELS: i16 = 3;

fn base(world: &BddWorld) -> DrawingViewInfo {
    view_of_kind(world, "base")
}

fn child(world: &BddWorld) -> DrawingViewInfo {
    view_of_kind(world, "projected")
}

fn edit_base(world: &mut BddWorld) {
    let base = base(world);
    open_view(world, &base);
}

fn model_path(world: &BddWorld) -> String {
    let model = world.drawing.model_reference.clone();
    model.expect("a model that an earlier step made available")
}

/// The browser shows the projected view with a larger indent, directly below its parent.
fn assert_child_row(world: &BddWorld) {
    let (base, child) = (base(world), child(world));
    assert_eq!(child.base_view, base.name, "the parent of {:?}", child.name);
    let place = |name: &str| {
        browser_row(world, name)
            .bounds
            .expect("a row on the screen")
    };
    let [parent, nested] = [place(&base.name), place(&child.name)];
    assert!(
        nested[1] > parent[1] && nested[0] > parent[0],
        "browser rows: expected {nested:?} in {parent:?}"
    );
    assert_eq!(list_views(world).len(), 2);
}
