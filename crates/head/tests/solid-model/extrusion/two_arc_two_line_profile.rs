// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber regression for issue #4212: extruding a closed two-arc, two-line
//! profile on a tilted fixed-frame work plane for Cut (positive & negative), Join, and New Solid.
use super::super::ApplicationWorld;
use cucumber::{StatsWriter as _, World as _, given, then, when};
use oblikovati_api::{
    client::Client,
    json::EmptyObject,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs,
        CreateWorkPlaneArgs, SketchArgs,
    },
};
use std::path::PathBuf;

const ORIGIN_CM: [f64; 3] = [
    -5.6918949666668895e-18,
    -0.03947300232920622,
    -0.13205652381991434,
];
const X_AXIS: [f64; 3] = [-1.0, -4.129655938309494e-17, 1.2343950435497456e-17];
const Y_AXIS: [f64; 3] = [
    -4.310195969135864e-17,
    0.9581132662832115,
    -0.2863895406122855,
];

#[given("a new part document with a 43.1 mm radius cylinder for two-arc two-line extrusion")]
fn given_cylinder_for_two_arc_two_line(world: &mut ApplicationWorld) {
    world.key(oblikovati_viewport::ViewportPhysicalKey::N, true);
    world.click_text("Standard metric part");
    world.expect_text("millimeters (mm)");
    world.click_text("Create");
    world.pump(Vec::new());

    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .unwrap();
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: 0,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "43.1 mm".into(),
            ..Default::default()
        })
        .unwrap();
    let base_args = serde_json::json!({
        "sketchIndex": 0,
        "profileIndex": 0,
        "distance": "55 mm",
        "operation": "new",
    });
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: serde_json::from_value(base_args).unwrap(),
        })
        .unwrap();
}

#[when("the user authors the closed two-arc, two-line profile on the tilted work plane")]
fn when_author_two_arc_two_line_profile(world: &mut ApplicationWorld) {
    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(ORIGIN_CM.to_vec()),
            x_axis: Some(X_AXIS.to_vec()),
            y_axis: Some(Y_AXIS.to_vec()),
            ..Default::default()
        })
        .unwrap();
    let si = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .unwrap()
        .sketch_index;
    assert_eq!(si, 1);

    let add_arc = |pts: [[f64; 2]; 3], ccw: bool| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "arc".into(),
                variant: "centerStartEnd".into(),
                points: Some(
                    pts.iter()
                        .map(|p| Some(vec![p[0] / 10.0, p[1] / 10.0]))
                        .collect(),
                ),
                ccw,
                ..Default::default()
            })
            .unwrap()
            .entity_id
    };
    let add_line = |pts: [[f64; 2]; 2]| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "line".into(),
                points: Some(
                    pts.iter()
                        .map(|p| Some(vec![p[0] / 10.0, p[1] / 10.0]))
                        .collect(),
                ),
                ..Default::default()
            })
            .unwrap()
            .entity_id
    };

    let a1 = add_arc([[18.5, -12.5], [2.75, -22.205024], [18.5, 6.0]], true);
    let a2 = add_arc([[-18.5, -12.5], [-2.75, -22.205024], [-18.5, 6.0]], false);
    let l1 = add_line([[-2.75, -22.205024], [2.75, -22.205024]]);
    let l2 = add_line([[-18.5, 6.0], [18.5, 6.0]]);

    let [_, a1_s, a1_e] = sketch_arc_points(world, 1, a1);
    let [_, a2_s, a2_e] = sketch_arc_points(world, 1, a2);
    let [l1_s, l1_e] = sketch_line_points(world, 1, l1);
    let [l2_s, l2_e] = sketch_line_points(world, 1, l2);

    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    for pair in [[a1_s, l1_e], [a1_e, l2_e], [a2_s, l1_s], [a2_e, l2_s]] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: 1,
                kind: "coincident".into(),
                entities: Some(pair.to_vec()),
                ..Default::default()
            })
            .unwrap();
    }
}

#[then("the two-arc two-line sketch reports one closed profile")]
fn then_one_closed_profile(world: &mut ApplicationWorld) {
    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    let profiles = client
        .sketch()
        .profiles(&SketchArgs { sketch_index: 1 })
        .unwrap()
        .profiles
        .unwrap_or_default();
    assert_eq!(profiles.len(), 1);
    assert!(profiles[0].closed);
    assert!((profiles[0].area - 23.15).abs() < 0.05);
}

#[when(
    "the user extrudes the two-arc two-line profile as Cut positive, Cut negative, Join, and New Solid"
)]
fn when_extrude_all_operations(world: &mut ApplicationWorld) {
    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    for (operation, direction) in [
        ("cut", "positive"),
        ("cut", "negative"),
        ("join", "positive"),
        ("new", "positive"),
    ] {
        let args = serde_json::json!({
            "sketchIndex": 1,
            "profileIndex": 0,
            "distance": "18.8 mm",
            "operation": operation,
            "direction": direction,
        });
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(args).unwrap(),
            })
            .unwrap_or_else(|err| {
                panic!("extrude ({operation}, {direction}) failed: {err}");
            });
    }
    world.pump(Vec::new());
}

#[then("all four two-arc two-line extrusion operations succeed")]
fn then_all_four_extrusion_operations_succeed(world: &mut ApplicationWorld) {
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
    // Base cylinder + 4 operations (Cut positive, Cut negative, Join, New Solid) + 1 work plane.
    assert!(session.snapshot().work_geometry.features().len() >= 5);
    let bodies = Client::new(world.app().owner.document_host())
        .body()
        .list(&EmptyObject {})
        .unwrap()
        .bodies
        .unwrap_or_default();
    assert_eq!(bodies.len(), 2, "expected base solid plus New Solid body");
    assert!(bodies.iter().all(|body| body.solid));
}

fn sketch_arc_points(world: &mut ApplicationWorld, sketch_idx: usize, arc_id: u64) -> [u64; 3] {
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
    let arc = session.snapshot().sketches.sketches()[sketch_idx]
        .geometry()
        .arcs()
        .iter()
        .find(|a| a.id.0 == arc_id)
        .unwrap();
    [arc.center.0, arc.start.0, arc.end.0]
}

fn sketch_line_points(world: &mut ApplicationWorld, sketch_idx: usize, line_id: u64) -> [u64; 2] {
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
    let line = session.snapshot().sketches.sketches()[sketch_idx]
        .geometry()
        .lines()
        .iter()
        .find(|l| l.id.0 == line_id)
        .unwrap();
    [line.endpoints[0].0, line.endpoints[1].0]
}

#[test]
fn extrude_two_arc_two_line_profile_cucumber_scenario() {
    use cucumber::WriterExt as _;
    use cucumber::writer;
    let feature_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/solid-model/extrusion/two_arc_two_line_profile.feature");
    std::thread::Builder::new()
        .name("two-arc-two-line-bdd".into())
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
