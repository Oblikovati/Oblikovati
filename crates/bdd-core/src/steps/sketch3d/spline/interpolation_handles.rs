// SPDX-License-Identifier: GPL-2.0-only
//! Interpolation spline handle and handle-constraint selection steps for `sketch3d/spline` (#4303).

use crate::steps::expect;
use crate::steps::sketch3d::arc::live::{click_viewport, count_kind, verify_frame};
use crate::world::BddWorld;

pub fn frame_handle_glyph(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::set_camera_view(
        world,
        [2.0, 1.5, 10.0],
        [2.0, 1.5, 0.0],
        "spline-handle-glyph-view",
    );
}

pub fn aim_and_click_handle(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::set_camera_view(
        world,
        [5.0, 0.0, 0.6],
        [0.0, 0.0, 0.6],
        "spline-handle-click",
    );
    click_viewport(world, 0, 0);
    expect::selected(world, 1);
}

pub fn given_select_interp_first_entity(world: &mut BddWorld, entity: &str) {
    match entity {
        "handle constraint" => {
            frame_handle_glyph(world);
            crate::steps::sketch3d::marks::click(world, 0);
            crate::steps::sketch3d::marks::selection_is(world, &[true]);
        }
        "handle" | "spline handle" => aim_and_click_handle(world),
        "endpoint" => {
            crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [4.0, 0.0, 0.0]);
            expect::selected(world, 1);
        }
        "spline curve" => {
            let pt = if count_kind(
                world,
                oblikovati_api::types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE
                    .0
                    .as_ref(),
            ) > 0
            {
                [2.25, 0.5, 0.0]
            } else {
                [2.0, 1.5, 0.0]
            };
            crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, pt);
            expect::selected(world, 1);
        }
        other => panic!("unexpected spline entity {other:?}"),
    }
}

pub fn then_assert_interp_sole_selection(world: &mut BddWorld, expected: &str) {
    verify_frame(
        world,
        &format!("spline-sole-{}", expected.replace(' ', "-")),
    );
}
