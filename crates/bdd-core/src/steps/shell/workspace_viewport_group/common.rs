// SPDX-License-Identifier: GPL-2.0-only
//! Workspace layout & viewport helpers delegating shared operations to
//! [`crate::steps::shell::shared`].

use crate::world::BddWorld;
use oblikovati_api::types::ViewOrientationTypeEnum;
use oblikovati_api::wire::SetOrientationArgs;

pub fn set_view_orientation(world: &BddWorld, orientation: ViewOrientationTypeEnum) {
    world
        .client()
        .expect("wire client")
        .view()
        .set_orientation(&SetOrientationArgs {
            document: 0,
            orientation,
            fit: true,
        })
        .expect("view.setOrientation should succeed");
}
