// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber regression for issue #4211: long feature histories on one
//! body must not fail at derived reference depth 8, must preserve modified face
//! identity, and must keep encoded reference keys bounded below MAX_BYTES.
use super::super::ApplicationWorld;
use cucumber::{StatsWriter as _, World as _, given, then, when};
use oblikovati_api::{
    client::Client,
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs, ModelHealthArgs, ModelHealthResult,
    },
};
use std::{cell::RefCell, path::PathBuf};

const CUT_COUNT: usize = 50;
const MAX_DERIVED_BYTES: usize = 16384;

#[derive(Default)]
struct LongHistoryMetrics {
    health: ModelHealthResult,
    feature_count: usize,
    base_face_after_2: String,
    base_face_after_9: String,
    base_face_after_50: String,
    max_key_bytes: usize,
}

thread_local! {
    static LONG_HISTORY: RefCell<LongHistoryMetrics> = RefCell::new(LongHistoryMetrics::default());
}

fn planar_base_face_key(world: &mut ApplicationWorld) -> String {
    let client = Client::new(world.app().owner.document_host());
    let refs = client
        .model()
        .reference_keys()
        .expect("reference_keys should succeed");
    let bodies = refs.bodies.expect("expected bodies in reference_keys");
    assert_eq!(bodies.len(), 1, "expected one solid body");
    let faces = bodies[0].faces.as_ref().expect("expected face keys");
    let base = faces
        .iter()
        .find(|face| {
            face.kind == "plane"
                && face
                    .point
                    .as_deref()
                    .and_then(|p| p.get(2))
                    .is_some_and(|z| z.abs() < 1e-3)
        })
        .expect("expected z=0 planar base face");
    base.key.clone()
}

fn max_reference_key_bytes(world: &mut ApplicationWorld) -> usize {
    let client = Client::new(world.app().owner.document_host());
    let refs = client
        .model()
        .reference_keys()
        .expect("reference_keys should succeed");
    let bodies = refs.bodies.expect("expected bodies in reference_keys");
    let mut max_bytes = 0usize;
    for body in &bodies {
        for face in body.faces.as_deref().unwrap_or_default() {
            assert_eq!(face.key.len() % 2, 0, "expected hex-encoded face key");
            max_bytes = max_bytes.max(face.key.len() / 2);
        }
        for edge in body.edges.as_deref().unwrap_or_default() {
            assert_eq!(edge.key.len() % 2, 0, "expected hex-encoded edge key");
            max_bytes = max_bytes.max(edge.key.len() / 2);
        }
        for vertex in body.vertices.as_deref().unwrap_or_default() {
            assert_eq!(vertex.key.len() % 2, 0, "expected hex-encoded vertex key");
            max_bytes = max_bytes.max(vertex.key.len() / 2);
        }
    }
    max_bytes
}

#[given("a new part document is open for long feature history regression")]
fn given_new_part_for_long_history(world: &mut ApplicationWorld) {
    LONG_HISTORY.with(|cell| *cell.borrow_mut() = LongHistoryMetrics::default());
    world.key(oblikovati_viewport::ViewportPhysicalKey::N, true);
    world.click_text("Standard metric part");
    world.expect_text("millimeters (mm)");
    world.click_text("Create");
    world.pump(Vec::new());
}

#[when("the user builds a cylinder and applies fifty cuts to the same body")]
fn when_build_cylinder_and_fifty_cuts(world: &mut ApplicationWorld) {
    {
        let client = Client::new(world.app().owner.document_host());
        let base_sketch = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .expect("create base sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: base_sketch.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![0.0, 0.0])]),
                radius: "40 mm".into(),
                ..Default::default()
            })
            .expect("add base circle");
        let base_args = serde_json::json!({
            "sketchIndex": base_sketch.sketch_index,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        });
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(base_args).expect("encode base extrude args"),
            })
            .expect("add base cylinder");
    }

    let mut base_after_2 = String::new();
    let mut base_after_9 = String::new();

    // Arrange 50 non-overlapping 1 mm radius holes on a 10x5 grid well inside r=40 mm
    // (x in [-22.5..22.5] mm, y in [-10..10] mm, max center radius ~24.6 mm << 40 mm).
    for k in 0..CUT_COUNT {
        let col = (k % 10) as f64;
        let row = (k / 10) as f64;
        let cx_mm = (col - 4.5) * 5.0;
        let cy_mm = (row - 2.0) * 5.0;
        {
            let client = Client::new(world.app().owner.document_host());
            let sk = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "XY".into(),
                    ..Default::default()
                })
                .expect("create cut sketch");
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: sk.sketch_index,
                    kind: "circle".into(),
                    points: Some(vec![Some(vec![cx_mm, cy_mm])]),
                    radius: "1 mm".into(),
                    ..Default::default()
                })
                .expect("add cut circle");
            let cut_args = serde_json::json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": "5 mm",
                "operation": "cut",
                "direction": "positive",
            });
            client
                .features()
                .add(&AddFeatureArgs {
                    kind: "extrude".into(),
                    args: serde_json::from_value(cut_args).expect("encode cut extrude args"),
                })
                .unwrap_or_else(|err| panic!("cut {} failed: {err}", k + 1));
        }
        if k + 1 == 2 {
            base_after_2 = planar_base_face_key(world);
        } else if k + 1 == 9 {
            base_after_9 = planar_base_face_key(world);
        }
    }

    let base_after_50 = planar_base_face_key(world);
    let max_key_bytes = max_reference_key_bytes(world);
    let (health, feature_count) = {
        let client = Client::new(world.app().owner.document_host());
        let health = client
            .analysis()
            .model_health(&ModelHealthArgs::default())
            .expect("model_health should succeed");
        let tree = client.model().tree().expect("model tree should succeed");
        (health, tree.features.unwrap_or_default().len())
    };
    LONG_HISTORY.with(|cell| {
        *cell.borrow_mut() = LongHistoryMetrics {
            health,
            feature_count,
            base_face_after_2: base_after_2,
            base_face_after_9: base_after_9,
            base_face_after_50: base_after_50,
            max_key_bytes,
        };
    });
}

#[then("every feature in the long history is healthy")]
fn then_every_feature_healthy(_world: &mut ApplicationWorld) {
    LONG_HISTORY.with(|cell| {
        let m = cell.borrow();
        assert_eq!(m.feature_count, CUT_COUNT + 1);
        assert_eq!(m.health.overall, "ok");
        assert_eq!(m.health.sick_count, 0);
    });
}

#[then("the modified base face keeps the same reference key across all fifty cuts")]
fn then_base_face_key_stable(_world: &mut ApplicationWorld) {
    LONG_HISTORY.with(|cell| {
        let m = cell.borrow();
        assert!(!m.base_face_after_2.is_empty());
        assert_eq!(
            m.base_face_after_2, m.base_face_after_9,
            "base face reference key must stay identical after 9th cut"
        );
        assert_eq!(
            m.base_face_after_2, m.base_face_after_50,
            "base face reference key must stay identical after 50th cut"
        );
    });
}

#[then("every reference key remains below the derived reference byte limit")]
fn then_keys_below_byte_limit(_world: &mut ApplicationWorld) {
    LONG_HISTORY.with(|cell| {
        let m = cell.borrow();
        assert!(
            m.max_key_bytes > 0 && m.max_key_bytes < MAX_DERIVED_BYTES,
            "expected bounded key bytes < {MAX_DERIVED_BYTES}, got {}",
            m.max_key_bytes
        );
    });
}

#[test]
fn long_feature_history_fifty_cuts_cucumber_scenario() {
    use cucumber::WriterExt as _;
    use cucumber::writer;
    let feature_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/solid-model/extrusion/long_feature_history.feature");
    std::thread::Builder::new()
        .name("long-feature-history".into())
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
