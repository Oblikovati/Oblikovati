// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber regression for issue #4209: extruding a fully constrained
//! closed sketch built from two lines, four corner arcs, and two large arcs.
use super::super::ApplicationWorld;
use cucumber::{StatsWriter as _, World as _, given, then, when};
use oblikovati_api::{
    client::Client,
    json::EmptyObject,
    wire::{
        AddConstraintArgs, AddDimensionArgs, AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs,
        SketchArgs,
    },
};
use std::path::PathBuf;

#[given("a new part document is open for tangent-arc loop extrusion")]
fn given_new_part_for_tangent_arc_loop(world: &mut ApplicationWorld) {
    world.key(oblikovati_viewport::ViewportPhysicalKey::N, true);
    world.click_text("Standard metric part");
    world.expect_text("millimeters (mm)");
    world.click_text("Create");
    world.pump(Vec::new());
}

#[when("the user authors the constrained tangent-arc and line loop on the XY plane")]
fn when_author_tangent_arc_loop(world: &mut ApplicationWorld) {
    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .unwrap();

    // Add a fixed origin reference point at (0, 0) so the loop is fully constrained.
    let origin = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: 0,
            kind: "point".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            ..Default::default()
        })
        .unwrap()
        .entity_id;
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: 0,
            kind: "fix".into(),
            entities: Some(vec![origin]),
            ..Default::default()
        })
        .unwrap();

    // Six CCW arcs (two large top/bottom arcs, four corner arcs) and two vertical lines.
    // Issue #4209 coordinates are in mm; the wire API expects centimetres (mm / 10.0).
    let add_arc = |pts: [[f64; 2]; 3]| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: 0,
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
            .unwrap()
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
                sketch_index: 0,
                kind: "line".into(),
                points: Some(
                    pts.iter()
                        .map(|p| Some(vec![p[0] / 10.0, p[1] / 10.0]))
                        .collect(),
                ),
                ..Default::default()
            })
            .unwrap()
    };
    let l_right = add_line([[28.0, -26.391], [28.0, 26.391]]);
    let l_left = add_line([[-28.0, 26.391], [-28.0, -26.391]]);

    // Each added arc creates [center, start, end] points; each line creates [start, end].
    let [a_top_c, a_top_s, a_top_e] = arc_points(world, a_top.entity_id);
    let [a_bot_c, a_bot_s, a_bot_e] = arc_points(world, a_bot.entity_id);
    let [_, a_tr_s, a_tr_e] = arc_points(world, a_tr.entity_id);
    let [_, a_tl_s, a_tl_e] = arc_points(world, a_tl.entity_id);
    let [a_bl_c, a_bl_s, a_bl_e] = arc_points(world, a_bl.entity_id);
    let [a_br_c, a_br_s, a_br_e] = arc_points(world, a_br.entity_id);
    let [l_r_s, l_r_e] = line_points(world, l_right.entity_id);
    let [l_l_s, l_l_e] = line_points(world, l_left.entity_id);

    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    for pair in [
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
    ] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: 0,
                kind: "coincident".into(),
                entities: Some(pair.to_vec()),
                ..Default::default()
            })
            .unwrap();
    }
    for pair in [
        [a_tr.entity_id, a_tl.entity_id],
        [a_tr.entity_id, a_bl.entity_id],
        [a_tr.entity_id, a_br.entity_id],
        [a_top.entity_id, a_bot.entity_id],
    ] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: 0,
                kind: "equalRadius".into(),
                entities: Some(pair.to_vec()),
                ..Default::default()
            })
            .unwrap();
    }
    for pair in [
        [l_right.entity_id, a_tr.entity_id],
        [l_left.entity_id, a_tl.entity_id],
    ] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: 0,
                kind: "tangent".into(),
                entities: Some(pair.to_vec()),
                ..Default::default()
            })
            .unwrap();
    }
    for pair in [
        [l_l_e, a_bl_c],
        [l_r_s, a_br_c],
        [l_r_e, l_l_s],
        [l_r_s, l_l_e],
    ] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: 0,
                kind: "horizontal".into(),
                entities: Some(pair.to_vec()),
                ..Default::default()
            })
            .unwrap();
    }
    for (kind, entities, expr) in [
        ("radius", vec![a_top.entity_id], "43.1 mm"),
        ("radius", vec![a_tr.entity_id], "20 mm"),
        ("distance", vec![origin, l_r_e], "38.477070 mm"),
        ("distance", vec![origin, l_r_s], "38.477070 mm"),
        ("distance", vec![l_r_e, l_l_s], "56 mm"),
        ("distance", vec![l_r_e, l_r_s], "52.782 mm"),
    ] {
        client
            .dimension()
            .add(&AddDimensionArgs {
                sketch_index: 0,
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
            .unwrap_or_else(|err| panic!("dimension {kind} {expr} failed: {err}"));
    }
    world.pump(Vec::new());
}

#[then("the sketch is fully constrained with zero degrees of freedom and zero redundancies")]
fn then_sketch_fully_constrained(world: &mut ApplicationWorld) {
    let owner = &mut world.app().owner;
    let status = Client::new(owner.document_host())
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: 0 })
        .unwrap();
    assert_eq!(status.status, "well");
    assert_eq!(status.dof, 0);
    assert_eq!(status.redundant, 0);
}

#[when("the user extrudes the tangent-arc loop profile by 55 mm")]
fn when_extrude_tangent_arc_loop(world: &mut ApplicationWorld) {
    let owner = &mut world.app().owner;
    let args = serde_json::json!({
        "sketchIndex": 0,
        "profileIndex": 0,
        "distance": "55 mm",
        "operation": "new",
    });
    Client::new(owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: serde_json::from_value(args).unwrap(),
        })
        .unwrap();
    world.pump(Vec::new());
}

#[then("the extrusion feature is created from an 8-curve closed profile")]
fn then_extrusion_created_with_eight_curves(world: &mut ApplicationWorld) {
    let doc = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap();
    assert_eq!(session.snapshot().work_geometry.features().len(), 1);
    let sketch = &session.snapshot().sketches.sketches()[0];
    assert_eq!(
        sketch.geometry().lines().len() + sketch.geometry().arcs().len(),
        8
    );
    let bodies = Client::new(world.app().owner.document_host())
        .body()
        .list(&EmptyObject {})
        .unwrap()
        .bodies
        .unwrap_or_default();
    assert_eq!(bodies.len(), 1, "expected one extruded solid body");
    assert!(bodies[0].solid, "expected a closed solid body");
    assert_eq!(
        bodies[0].faces, 10,
        "expected 2 end caps + 8 side faces for the 8-curve closed profile"
    );
}

fn arc_points(world: &mut ApplicationWorld, arc_id: u64) -> [u64; 3] {
    let doc = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap();
    let arc = session.snapshot().sketches.sketches()[0]
        .geometry()
        .arcs()
        .iter()
        .find(|a| a.id.0 == arc_id)
        .unwrap();
    [arc.center.0, arc.start.0, arc.end.0]
}

fn line_points(world: &mut ApplicationWorld, line_id: u64) -> [u64; 2] {
    let doc = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap();
    let line = session.snapshot().sketches.sketches()[0]
        .geometry()
        .lines()
        .iter()
        .find(|l| l.id.0 == line_id)
        .unwrap();
    [line.endpoints[0].0, line.endpoints[1].0]
}

#[test]
fn extrude_tangent_arc_loop_cucumber_scenario() {
    use cucumber::WriterExt as _;
    use cucumber::writer;
    let feature_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/solid-model/extrusion/tangent_arc_loop.feature");
    std::thread::Builder::new()
        .name("tangent-arc-loop-bdd".into())
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                ApplicationWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(world) = world {
                                world.close();
                            }
                        })
                    })
                    .run(feature_path),
            );
            assert_eq!(result.failed_steps(), 0);
            assert_eq!(result.skipped_steps(), 0);
            assert_eq!(result.passed_steps(), 5);
        })
        .unwrap()
        .join()
        .unwrap();
}
