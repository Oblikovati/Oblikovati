// SPDX-License-Identifier: GPL-2.0-only
//! Make selection sets and read them in the Selection Sets window (#4405).

use super::{
    audit::collections::{add_flat_patch, body_keys},
    nav_pick::view_pick::assert_reported,
    shared::{click_ui_widget, start_named_tool},
    tool_windows::{fill_field, open_tool},
};
use crate::{
    steps::{
        expect,
        shell::live_controls::{await_control, click},
    },
    world::BddWorld,
};
use oblikovati_api::wire::SelectArgs;

const CREATE: &str = "Create Selection Set";
const LISTER: &str = "Selection Sets";
pub(crate) const PICK: &str = "Update Selection";
const RADIO: &str = "radio button";

/// Choose a radio button of the open window.
///
/// # Example
/// `choose_radio(world, "Auto Update");`
pub(crate) fn choose_radio(world: &mut BddWorld, name: &str) {
    click(world, RADIO, name);
    expect::radio_chosen(world, name);
}

/// Save the picked objects as the set `set`. `members` is "Multiple" or "Exclusive".
///
/// # Example
/// `save_picks(world, "hood", "Exclusive");`
pub(crate) fn save_picks(world: &mut BddWorld, set: &str, members: &str) {
    open_tool(world, CREATE);
    fill_field(world, "Set Name", set);
    choose_radio(world, members);
    click_ui_widget(world, "OK");
}

/// Save the bodies of the features `surfaces` as the set `set`. They stay picked.
///
/// # Example
/// `create_set(world, "hood", "Multiple", &["Panel1", "Panel2"]);`
pub(crate) fn create_set(world: &mut BddWorld, set: &str, members: &str, surfaces: &[&str]) {
    let args = SelectArgs {
        refs: Some(body_keys(world, surfaces)),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    let picked = client.model().select(&args);
    picked.unwrap_or_else(|e| panic!("model.select({args:?}): {e}"));
    save_picks(world, set, members);
    expect::panel_open(world, &[CREATE], false);
}

/// Make one flat surface for each name, side by side, and save them as the set `set`. No object
/// stays picked.
///
/// # Example
/// `create_set_of_surfaces(world, "hood", &["Panel1", "Panel2"]);`
pub(crate) fn create_set_of_surfaces(world: &mut BddWorld, set: &str, surfaces: &[&str]) {
    for (index, name) in surfaces.iter().enumerate() {
        let x = 15.0 * index as f64;
        add_flat_patch(world, name, [x, x + 10.0], [0.0, 10.0]);
    }
    create_set(world, set, "Multiple", surfaces);
    start_named_tool(world, "Pick Nothing");
    assert_reported(world, &[]);
}

/// Open the window and choose the set `set` in it. The window stays open.
///
/// # Example
/// `open_set(world, "hood");`
pub(crate) fn open_set(world: &mut BddWorld, set: &str) {
    open_tool(world, LISTER);
    choose_radio(world, set);
}

/// The window lists each of the `sets`.
///
/// # Example
/// `assert_listed(world, &["hood", "roof"]);`
pub(crate) fn assert_listed(world: &mut BddWorld, sets: &[&str]) {
    open_tool(world, LISTER);
    for set in sets {
        await_control(world, RADIO, set);
    }
}

/// The set has the bodies of these features and no other ones.
///
/// # Example
/// `assert_set_members(world, "hood", &["Panel1", "Panel2"]);`
pub(crate) fn assert_set_members(world: &mut BddWorld, set: &str, surfaces: &[&str]) {
    open_set(world, set);
    click_ui_widget(world, PICK);
    assert_reported(world, surfaces);
}

/// # Example
/// `assert_exclusive(world, "roof", false);`
pub(crate) fn assert_exclusive(world: &mut BddWorld, set: &str, exclusive: bool) {
    open_set(world, set);
    expect::widget_checked(world, &["Exclusive"], exclusive);
}
