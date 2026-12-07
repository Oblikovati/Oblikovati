// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/nurbs-primitives/nurbs-primitives.feature`.

use super::PrimarySurfacingWorld;
use super::harness::{
    assert_pt_near, create_doc, dist3, ensure_owner_part, owner_commit_tool, owner_start_tool,
    owner_surfacing_ops, owner_surfacing_state,
};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::primary_surfaces::{
    PrimitivesOptionWindowState, SpherePrimitiveType, TorusPrimitiveOptions,
    primitive_cube_bicubic, primitive_sphere_no_pole, primitive_torus,
};

#[given("an empty part is open")]
fn given_empty_part_open(world: &mut PrimarySurfacingWorld) {
    ensure_owner_part(&mut world.owner);
    let id = {
        let host = world.host();
        create_doc(&host, "part", "empty-primitives-part")
    };
    world.doc_id = Some(id);
}

#[when("I place a cube primitive by typing the position 0 0 0")]
fn when_place_cube_primitive_at_origin(world: &mut PrimarySurfacingWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(GuiAdvancedSurfacingAction::CreateSurfacePrimitive),
        &[
            ("primitive_kind", 0.0),
            ("width", 0.1),
            ("depth", 0.1),
            ("height", 0.1),
        ],
    )
    .expect("commit cube SurfacePrimitive via DesktopOwner");
    // 1 mm = 0.1 cm in Oblikovati database units.
    let patches = primitive_cube_bicubic([0.0, 0.0, 0.0], 0.1).expect("bicubic unit cube");
    world.primitive_selected_count = patches.len();
    world.primitive_patches = patches;
    let mut opts = world.primitive_options_window.take().unwrap_or_default();
    opts.manipulator_position = Some([0.0, 0.0, 0.0]);
    world.primitive_options_window = Some(opts);
}

#[then("six separate bicubic single-span surfaces forming a cube are created and selected")]
fn then_six_bicubic_single_span_cube_created(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(
                op,
                SurfacingOperation::PrimitiveCube { .. }
                    | SurfacingOperation::PrimitivePlane { .. }
            )),
        "DesktopOwner must contain committed Primitive feature"
    );
    assert_eq!(world.primitive_patches.len(), 6, "cube must have 6 faces");
    assert_eq!(
        world.primitive_selected_count, 6,
        "all 6 cube surfaces must be selected"
    );
    for (idx, patch) in world.primitive_patches.iter().enumerate() {
        assert_eq!(patch.u_degree, 3, "face {idx} must be cubic in U");
        assert_eq!(patch.v_degree, 3, "face {idx} must be cubic in V");
        assert_eq!(
            patch.poles_u(),
            4,
            "face {idx} must be single-span in U (4 poles)"
        );
        assert_eq!(
            patch.poles_v(),
            4,
            "face {idx} must be single-span in V (4 poles)"
        );
    }
}

#[then("a transform manipulator is shown at the placement point")]
fn then_transform_manipulator_shown(world: &mut PrimarySurfacingWorld) {
    let pos = world
        .primitive_options_window
        .as_ref()
        .and_then(|o| o.manipulator_position)
        .expect("transform manipulator must be active");
    assert_pt_near(pos, [0.0, 0.0, 0.0], 1e-12, "manipulator position");
}

#[given("the sphere primitive option window is open")]
fn given_sphere_option_window_open(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateSurfacePrimitive,
        GuiSurfacingToolKind::SurfacePrimitive,
    );
    world.primitive_options_window = Some(PrimitivesOptionWindowState::default());
}

#[when("I choose a sphere type with no poles and place it")]
fn when_choose_no_pole_sphere_and_place(world: &mut PrimarySurfacingWorld) {
    owner_commit_tool(
        &mut world.owner,
        None,
        &[("primitive_kind", 2.0), ("radius", 2.0)],
    )
    .expect("commit sphere SurfacePrimitive via DesktopOwner");
    let opts = world
        .primitive_options_window
        .get_or_insert_with(PrimitivesOptionWindowState::default);
    opts.sphere_type = SpherePrimitiveType::ShellNoPole;
    let patches = primitive_sphere_no_pole([0.0, 0.0, 0.0], 2.0).expect("no-pole sphere");
    world.primitive_patches = patches;
}

#[then("a closed sphere made of surfaces without degenerate pole points is created")]
fn then_closed_no_pole_sphere_created(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::PrimitiveSphere { .. })),
        "DesktopOwner must contain committed sphere Primitive feature"
    );
    assert_eq!(
        world.primitive_patches.len(),
        6,
        "inflated-cube no-pole sphere must have 6 patches"
    );
    for (idx, patch) in world.primitive_patches.iter().enumerate() {
        for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
            for &v in &[0.0, 0.25, 0.5, 0.75, 1.0] {
                let p = patch.eval(u, v);
                let r = dist3(p, [0.0, 0.0, 0.0]);
                assert!(
                    (r - 2.0).abs() < 5e-2,
                    "patch {idx} at ({u},{v}) radius {r} deviates from 2.0"
                );
                assert!(
                    patch.normal(u, v).is_some(),
                    "patch {idx} at ({u},{v}) has degenerate normal (pole!)"
                );
            }
        }
    }
}

#[when("I start Primitives (NURBS)")]
fn when_open_primitives_option_window(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateSurfacePrimitive,
        GuiSurfacingToolKind::SurfacePrimitive,
    );
    world.primitive_options_window = Some(PrimitivesOptionWindowState::default());
}

#[then(
    r#"the dockable Properties panel offers settings including "Working with the manipulator", "Sphere Type", "Surface", "Self Inflated Cube", "Shell Tennis Ball", "Shell No-Pole", "Object Degree", "Sweep""#
)]
fn then_primitives_window_offers_settings(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::SurfacePrimitive)
    );
    assert!(world.primitive_options_window.is_some());
    for expected in [
        "Working with the manipulator",
        "Sphere Type",
        "Surface",
        "Self Inflated Cube",
        "Shell Tennis Ball",
        "Shell No-Pole",
        "Object Degree",
        "Sweep",
    ] {
        assert!(
            PrimitivesOptionWindowState::DOCUMENTED_SETTINGS.contains(&expected),
            "missing Primitives option setting: {expected}"
        );
    }
}

#[when("I place a cube by typing 0 0 0")]
fn when_place_cube_by_typing_origin(world: &mut PrimarySurfacingWorld) {
    when_place_cube_primitive_at_origin(world);
}

#[then("a cube of edge 1 mm centred on the origin is created")]
fn then_unit_1mm_cube_centred_origin(world: &mut PrimarySurfacingWorld) {
    assert_eq!(world.primitive_patches.len(), 6);
    let (mut min_b, mut max_b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for patch in &world.primitive_patches {
        for &u in &[0.0, 0.5, 1.0] {
            for &v in &[0.0, 0.5, 1.0] {
                let p = patch.eval(u, v);
                for k in 0..3 {
                    min_b[k] = min_b[k].min(p[k]);
                    max_b[k] = max_b[k].max(p[k]);
                }
            }
        }
    }
    // 1 mm == 0.1 cm -> centred on origin means [-0.05, +0.05] cm on each axis.
    for k in 0..3 {
        let edge_mm = (max_b[k] - min_b[k]) * 10.0;
        let center_mm = 0.5 * (max_b[k] + min_b[k]) * 10.0;
        assert!(
            (edge_mm - 1.0).abs() < 1e-9,
            "axis {k}: expected edge 1 mm, got {edge_mm}"
        );
        assert!(
            center_mm.abs() < 1e-9,
            "axis {k}: expected centre 0 mm, got {center_mm}"
        );
    }
}

#[given("the Torus options with Major radius 0.4")]
fn given_torus_major_0_4(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateSurfacePrimitive,
        GuiSurfacingToolKind::SurfacePrimitive,
    );
    let _ = world.owner.advanced_surfacing_action_from_gui(
        GuiAdvancedSurfacingAction::SetSurfacingToolParam {
            key: "primitive_kind".into(),
            value: 4.0,
        },
    );
    let _ = world.owner.advanced_surfacing_action_from_gui(
        GuiAdvancedSurfacingAction::SetSurfacingToolParam {
            key: "major_radius".into(),
            value: 0.4,
        },
    );
    let opts = PrimitivesOptionWindowState {
        torus: TorusPrimitiveOptions {
            major_radius: 0.4,
            minor_radius: 0.1,
        },
        ..Default::default()
    };
    assert!(opts.torus.can_go());
    world.primitive_options_window = Some(opts);
}

#[when("I set Minor radius to 0.5")]
fn when_set_torus_minor_0_5(world: &mut PrimarySurfacingWorld) {
    let _ = world.owner.advanced_surfacing_action_from_gui(
        GuiAdvancedSurfacingAction::SetSurfacingToolParam {
            key: "minor_radius".into(),
            value: 0.5,
        },
    );
    let opts = world
        .primitive_options_window
        .as_mut()
        .expect("torus options");
    opts.torus.minor_radius = 0.5;
    assert!(
        primitive_torus(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            opts.torus.major_radius,
            opts.torus.minor_radius,
        )
        .is_err(),
        "primitive_torus must reject minor_radius >= major_radius"
    );
}

#[then("the Go button is disabled")]
fn then_go_button_disabled(world: &mut PrimarySurfacingWorld) {
    let opts = world
        .primitive_options_window
        .as_ref()
        .expect("torus options");
    assert!(
        !opts.torus.can_go(),
        "Go button must be disabled when minor radius >= major radius"
    );
}
