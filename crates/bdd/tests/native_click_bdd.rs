// SPDX-License-Identifier: GPL-2.0-only
//! One native click on each Linux backend: X11, and Wayland with
//! `cargo xtask bdd run --test live_native_click --compositor wayland-weston` (#4406).
#![allow(unused_crate_dependencies)]

use oblikovati_bdd::BddWorld;

#[test]
fn live_native_click_creates_a_part() {
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the live window");
    world.click_widget("New Part").expect("click New Part");
    let app = world.app().expect("the running application");
    app.pump_until("a part is open", 100, |app| {
        let open = app.client().documents().list().map_err(|e| e.to_string())?;
        let open = open.documents.unwrap_or_default();
        Ok(open.iter().any(|document| document.type_ == "part"))
    })
    .expect("the click on New Part creates a part");
    world.shutdown_app();
}
