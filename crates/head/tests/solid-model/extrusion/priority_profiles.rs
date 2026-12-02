// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD bindings for `extrusion-26` and `extrusion-27` (complex profile loops).
use super::super::ApplicationWorld;
use super::priority_helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    wire::{AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, SketchArgs},
};
use oblikovati_model::sketch::{SketchPointInput, SketchPrimitiveCreation, SketchSplineKind};
use std::cell::RefCell;

#[derive(Default)]
struct ProfileState {
    base_volume_mm3: f64,
    expected_area_mm2: f64,
    profile_count: usize,
}

thread_local! {
    static PROFILE: RefCell<ProfileState> = RefCell::new(ProfileState::default());
}

// ── extrusion-26: Tangent-arc + line loop Join ─────────────────────────────

#[given(
    "a sketch contains two large arcs, four corner arcs and two lines whose consecutive ends coincide"
)]
fn sketch_tangent_arc_loop(world: &mut ApplicationWorld) {
    PROFILE.with(|cell| *cell.borrow_mut() = ProfileState::default());
    new_metric_part(world);
    let base_sk = create_sketch_on_plane(world, "XY");
    add_circle(world, base_sk, [0.0, 0.0], 50.0);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": base_sk,
            "profileIndex": 0,
            "distance": "10 mm",
            "direction": "negative",
            "operation": "new",
        }),
    );
    let base_vol = body_volume_mm3(world, 0);
    let sk = create_sketch_on_plane(world, "XY");
    let client = Client::new(world.app().owner.document_host());
    let origin = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk,
            kind: "point".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            ..Default::default()
        })
        .expect("origin point")
        .entity_id;
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sk,
            kind: "fix".into(),
            entities: Some(vec![origin]),
            ..Default::default()
        })
        .expect("fix origin");
    let add_arc = |pts: [[f64; 2]; 3]| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk,
                kind: "arc".into(),
                variant: "centerStartEnd".into(),
                points: Some(
                    pts.iter()
                        .map(|p| Some(vec![p[0] / 10.0, p[1] / 10.0]))
                        .collect(),
                ),
                ccw: true,
                ..Default::default()
            })
            .expect("add arc")
            .entity_id
    };
    let a_top = add_arc([[0.0, 0.0], [26.5, 33.991], [-26.5, 33.991]]);
    let a_bot = add_arc([[0.0, 0.0], [-26.5, -33.991], [26.5, -33.991]]);
    let a_tr = add_arc([[8.0, 26.391], [28.0, 26.391], [26.5, 33.991]]);
    let a_tl = add_arc([[-8.0, 26.391], [-26.5, 33.991], [-28.0, 26.391]]);
    let a_bl = add_arc([[-8.0, -26.391], [-28.0, -26.391], [-26.5, -33.991]]);
    let a_br = add_arc([[8.0, -26.391], [26.5, -33.991], [28.0, -26.391]]);
    let add_line = |pts: [[f64; 2]; 2]| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk,
                kind: "line".into(),
                points: Some(
                    pts.iter()
                        .map(|p| Some(vec![p[0] / 10.0, p[1] / 10.0]))
                        .collect(),
                ),
                ..Default::default()
            })
            .expect("add line")
            .entity_id
    };
    let l_right = add_line([[28.0, -26.391], [28.0, 26.391]]);
    let l_left = add_line([[-28.0, 26.391], [-28.0, -26.391]]);

    let arc_pts = |world: &mut ApplicationWorld, id: u64| -> [u64; 3] {
        let doc = world.active_id();
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(doc)
            .expect("session");
        let geom = session.snapshot().sketches.sketches()[sk as usize].geometry();
        let arc = geom.arcs().iter().find(|a| a.id.0 == id).expect("arc");
        [arc.center.0, arc.start.0, arc.end.0]
    };
    let line_pts = |world: &mut ApplicationWorld, id: u64| -> [u64; 2] {
        let doc = world.active_id();
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(doc)
            .expect("session");
        let geom = session.snapshot().sketches.sketches()[sk as usize].geometry();
        let line = geom.lines().iter().find(|l| l.id.0 == id).expect("line");
        [line.endpoints[0].0, line.endpoints[1].0]
    };
    let [a_top_c, a_top_s, a_top_e] = arc_pts(world, a_top);
    let [a_bot_c, a_bot_s, a_bot_e] = arc_pts(world, a_bot);
    let [_, a_tr_s, a_tr_e] = arc_pts(world, a_tr);
    let [_, a_tl_s, a_tl_e] = arc_pts(world, a_tl);
    let [a_bl_c, a_bl_s, a_bl_e] = arc_pts(world, a_bl);
    let [a_br_c, a_br_s, a_br_e] = arc_pts(world, a_br);
    let [l_r_s, l_r_e] = line_pts(world, l_right);
    let [l_l_s, l_l_e] = line_pts(world, l_left);

    let client = Client::new(world.app().owner.document_host());
    let add_pair_constraints = |kind: &str, pairs: &[[u64; 2]]| {
        for pair in pairs {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: sk,
                    kind: kind.into(),
                    entities: Some(pair.to_vec()),
                    ..Default::default()
                })
                .expect(kind);
        }
    };
    add_pair_constraints(
        "coincident",
        &[
            [a_top_c, origin],
            [a_bot_c, origin],
            [l_r_e, a_tr_s],
            [a_tr_e, a_top_s],
            [a_top_e, a_tl_s],
            [a_tl_e, l_l_s],
            [l_l_e, a_bl_s],
            [a_bl_e, a_bot_s],
            [a_bot_e, a_br_s],
            [a_br_e, l_r_s],
        ],
    );
    add_pair_constraints(
        "equalRadius",
        &[[a_tr, a_tl], [a_tr, a_bl], [a_tr, a_br], [a_top, a_bot]],
    );
    add_pair_constraints("tangent", &[[l_right, a_tr], [l_left, a_tl]]);
    add_pair_constraints(
        "horizontal",
        &[
            [l_l_e, a_bl_c],
            [l_r_s, a_br_c],
            [l_r_e, l_l_s],
            [l_r_s, l_l_e],
        ],
    );
    for (kind, entities, expr) in [
        ("radius", vec![a_top], "43.1 mm"),
        ("radius", vec![a_tr], "20 mm"),
        ("distance", vec![origin, l_r_e], "38.477070 mm"),
        ("distance", vec![origin, l_r_s], "38.477070 mm"),
        ("distance", vec![l_r_e, l_l_s], "56 mm"),
        ("distance", vec![l_r_e, l_r_s], "52.782 mm"),
    ] {
        client
            .dimension()
            .add(&AddDimensionArgs {
                sketch_index: sk,
                kind: kind.into(),
                entities: Some(entities),
                expression: expr.into(),
                orientation: if kind == "distance" {
                    "aligned".into()
                } else {
                    String::new()
                },
                ..Default::default()
            })
            .expect("dimension");
    }
    let expected_area_mm2 = solved_sketch_loop_area_mm2(world, sk as usize);
    PROFILE.with(|cell| {
        let mut s = cell.borrow_mut();
        s.base_volume_mm3 = base_vol;
        s.expected_area_mm2 = expected_area_mm2;
    });
    world.pump(Vec::new());
}

fn solved_sketch_loop_area_mm2(world: &mut ApplicationWorld, sketch_index: usize) -> f64 {
    let doc = world.active_id();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let geom = session.snapshot().sketches.sketches()[sketch_index].geometry();
    let mut area_cm2 = 0.0;
    for line in geom.lines() {
        let a = geom.point(line.endpoints[0]).expect("line start").position;
        let b = geom.point(line.endpoints[1]).expect("line end").position;
        area_cm2 += 0.5 * (a[0] * b[1] - b[0] * a[1]);
    }
    for arc in geom.arcs() {
        let c = geom.point(arc.center).expect("arc center").position;
        let s = geom.point(arc.start).expect("arc start").position;
        let e = geom.point(arc.end).expect("arc end").position;
        let r = (s[0] - c[0]).hypot(s[1] - c[1]);
        let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
        let mut a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
        if arc.counter_clockwise {
            while a1 <= a0 {
                a1 += std::f64::consts::TAU;
            }
        } else {
            while a1 >= a0 {
                a1 -= std::f64::consts::TAU;
            }
        }
        let n = 4096usize;
        let mut prev = s;
        for i in 1..=n {
            let a = a0 + (a1 - a0) * (i as f64 / n as f64);
            let cur = [c[0] + r * a.cos(), c[1] + r * a.sin()];
            area_cm2 += 0.5 * (prev[0] * cur[1] - cur[0] * prev[1]);
            prev = cur;
        }
    }
    area_cm2.abs() * 100.0
}

#[given("the sketch reports Fully Constrained")]
fn assert_sketch_fully_constrained(world: &mut ApplicationWorld) {
    let client = Client::new(world.app().owner.document_host());
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: 1 })
        .expect("constraint_status");
    assert_eq!(status.status, "well", "expected well-constrained sketch");
    assert_eq!(status.dof, 0, "expected 0 DOF");
    assert_eq!(status.redundant, 0, "expected 0 redundant constraints");
}

#[when("the user extrudes the profile 32 mm with Join onto a solid below it")]
fn extrude_tangent_loop_32mm_join(world: &mut ApplicationWorld) {
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": 1,
            "profileIndex": 0,
            "distance": "32 mm",
            "operation": "join",
        }),
    );
}

#[then("the extrusion is accepted and the model reports healthy")]
fn assert_extrusion_accepted_healthy(world: &mut ApplicationWorld) {
    assert_model_healthy(world);
    let browser = world.state().browser.expect("browser");
    assert!(!browser.bodies.is_empty(), "expected solid body");
}

#[then("the added volume equals the profile area times 32 mm within 0.01 percent")]
fn assert_added_volume_within_0_01_percent(world: &mut ApplicationWorld) {
    let total = body_volume_mm3(world, 0);
    let (base, area) = PROFILE.with(|c| {
        let s = c.borrow();
        (s.base_volume_mm3, s.expected_area_mm2)
    });
    let added = total - base;
    let expected = area * 32.0;
    let rel_err = ((added - expected) / expected).abs();
    assert!(
        rel_err < 1e-4,
        "expected added volume {expected:.4} mm^3 (area {area:.4} * 32), got {added:.4} mm^3 (rel_err={rel_err:.6})"
    );
}

// ── extrusion-27: Ellipse arc + two spline segments + two lines ────────────

#[given("a sketch closes a loop from an ellipse arc, two spline segments and two lines")]
fn sketch_ellipse_arc_and_splines(world: &mut ApplicationWorld) {
    PROFILE.with(|cell| *cell.borrow_mut() = ProfileState::default());
    new_metric_part(world);
    let base_sk = create_sketch_on_plane(world, "XY");
    add_rect_mm(world, base_sk, [-30.0, -30.0], [30.0, 30.0]);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": base_sk,
            "profileIndex": 0,
            "distance": "10 mm",
            "direction": "negative",
            "operation": "new",
        }),
    );
    let sk_idx = create_sketch_on_plane(world, "XY");
    let doc = world.active_id();
    let sketch_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .sketches
        .sketches()[sk_idx as usize]
        .id();
    let fit = SketchSplineKind::Fit {
        method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
    };
    let c45 = std::f64::consts::FRAC_PI_4.cos();
    let s45 = std::f64::consts::FRAC_PI_4.sin();
    let p_right = [1.5, 0.0];
    let p_left = [-1.5, 0.0];
    let p_bl = [-1.5, -0.6];
    let p_mid = [0.0, -0.7];
    let p_br = [1.5, -0.6];
    {
        let mut cmds = world.app().owner.document_commands(doc);
        let id_right = cmds
            .create_sketch_primitive(
                sketch_id,
                &SketchPrimitiveCreation::Point { position: p_right },
            )
            .expect("add p_right")
            .entity;
        let id_left = cmds
            .create_sketch_primitive(
                sketch_id,
                &SketchPrimitiveCreation::Point { position: p_left },
            )
            .expect("add p_left")
            .entity;
        let id_bl = cmds
            .create_sketch_primitive(
                sketch_id,
                &SketchPrimitiveCreation::Point { position: p_bl },
            )
            .expect("add p_bl")
            .entity;
        let id_mid = cmds
            .create_sketch_primitive(
                sketch_id,
                &SketchPrimitiveCreation::Point { position: p_mid },
            )
            .expect("add p_mid")
            .entity;
        let id_br = cmds
            .create_sketch_primitive(
                sketch_id,
                &SketchPrimitiveCreation::Point { position: p_br },
            )
            .expect("add p_br")
            .entity;
        // 1. Ellipse arc (top half of a=1.5cm, b=0.8cm ellipse)
        cmds.create_sketch_primitive(
            sketch_id,
            &SketchPrimitiveCreation::Spline {
                points: vec![
                    SketchPointInput::Owned(id_right),
                    SketchPointInput::New([1.5 * c45, 0.8 * s45]),
                    SketchPointInput::New([0.0, 0.8]),
                    SketchPointInput::New([-1.5 * c45, 0.8 * s45]),
                    SketchPointInput::Owned(id_left),
                ],
                kind: fit,
                closed: false,
                construction: false,
            },
        )
        .expect("add ellipse arc");
        // 2. Left line: p_left -> p_bl
        cmds.create_sketch_primitive(
            sketch_id,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::Owned(id_left),
                    SketchPointInput::Owned(id_bl),
                ],
                construction: false,
                centerline: false,
            },
        )
        .expect("add left line");
        // 3. First spline segment: p_bl -> p_mid
        cmds.create_sketch_primitive(
            sketch_id,
            &SketchPrimitiveCreation::Spline {
                points: vec![
                    SketchPointInput::Owned(id_bl),
                    SketchPointInput::New([-0.8, -1.0]),
                    SketchPointInput::Owned(id_mid),
                ],
                kind: fit,
                closed: false,
                construction: false,
            },
        )
        .expect("add spline 1");
        // 4. Second spline segment: p_mid -> p_br
        cmds.create_sketch_primitive(
            sketch_id,
            &SketchPrimitiveCreation::Spline {
                points: vec![
                    SketchPointInput::Owned(id_mid),
                    SketchPointInput::New([0.8, -1.0]),
                    SketchPointInput::Owned(id_br),
                ],
                kind: fit,
                closed: false,
                construction: false,
            },
        )
        .expect("add spline 2");
        // 5. Right line: p_br -> p_right
        cmds.create_sketch_primitive(
            sketch_id,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::Owned(id_br),
                    SketchPointInput::Owned(id_right),
                ],
                construction: false,
                centerline: false,
            },
        )
        .expect("add right line");
    }
    world.pump(Vec::new());
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let regions = oblikovati_martensite::certified_sketch_regions_with_policy(
        session.snapshot(),
        sketch_id,
        crate::part_scene::resolution_policy::desktop_policy(),
    )
    .expect("certified regions for ellipse+spline loop");
    PROFILE.with(|cell| cell.borrow_mut().profile_count = regions.len());
}

#[when("the user extrudes that profile 4 mm with Join")]
fn extrude_ellipse_spline_4mm_join(world: &mut ApplicationWorld) {
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": 1,
            "profileIndex": 0,
            "distance": "4 mm",
            "operation": "join",
        }),
    );
}

#[then("the region selector lists the loop as one closed profile")]
fn assert_one_closed_profile(_world: &mut ApplicationWorld) {
    let count = PROFILE.with(|c| c.borrow().profile_count);
    assert_eq!(count, 1, "expected exactly 1 closed profile, got {count}");
}
