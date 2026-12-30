// SPDX-License-Identifier: GPL-2.0-only
//! The choice of an option in the list of a tool panel, with the mouse (#4434).

use super::{helpers::wait_for_widget, view_ui::panel_offers};
use crate::{wait::wait_for, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::drawing::panel_fields::{
    choose_option, enter_text, open_options, replace_text,
};
use std::time::Duration;

const OPEN_SECTION_TIME: Duration = Duration::from_millis(700);

/// Show the fields of a panel section. A section that the user opened before stays open.
pub(crate) fn open_section(world: &mut BddWorld, title: &str, first_field: &str) {
    let _ = wait_for_widget(world, title);
    // An open section shows its fields some frames after its title, and a click then closes it.
    let nodes = || world.query_widgets().unwrap_or_default();
    let is_open = || nodes().iter().any(|node| node.name == first_field);
    if wait_for(OPEN_SECTION_TIME, || is_open().then_some(())).is_none() {
        crate::steps::shell::shared::click_control(world, title);
    }
    // A panel that opens again keeps its scroll position, and the fields can stand above it.
    panel_offers(world, &[first_field]);
}
