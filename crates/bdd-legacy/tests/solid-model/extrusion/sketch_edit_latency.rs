// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber regression for issue #4210: editing an unrelated sketch
//! after three solid features (cylinder + 10-curve join + 16-curve cut) must
//! not rebuild or re-tessellate existing solids.
use super::super::ApplicationWorld;
use cucumber::{StatsWriter as _, World as _, given, then, when};
use oblikovati_api::{
    client::Client,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs,
        CreateWorkPlaneArgs,
    },
};
use std::{cell::RefCell, path::PathBuf, time::Instant};

thread_local! {
    static LATENCY_METRICS: RefCell<(usize, f64)> = const { RefCell::new((0, 0.0)) };
}

enum Seg {
    Arc {
        center: [f64; 2],
        start: [f64; 2],
        end: [f64; 2],
        ccw: bool,
    },
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
}

const S3_SEGS: &[Seg] = &[
    Seg::Arc {
        center: [0.0, 0.0],
        start: [26.5, 33.990587],
        end: [-26.5, 33.990587],
        ccw: true,
    },
    Seg::Arc {
        center: [8.0, 26.391245],
        start: [28.0, 26.391245],
        end: [26.5, 33.990587],
        ccw: true,
    },
    Seg::Arc {
        center: [-8.0, 26.391245],
        start: [-28.0, 26.391245],
        end: [-26.5, 33.990587],
        ccw: false,
    },
    Seg::Arc {
        center: [-8.0, -26.391245],
        start: [-28.0, -26.391245],
        end: [-26.5, -33.990587],
        ccw: true,
    },
    Seg::Arc {
        center: [8.0, -26.391245],
        start: [28.0, -26.391245],
        end: [26.5, -33.990587],
        ccw: false,
    },
    Seg::Arc {
        center: [0.0, 0.0],
        start: [26.5, -33.990587],
        end: [-26.5, -33.990587],
        ccw: false,
    },
    Seg::Line {
        start: [28.0, -26.391245],
        end: [28.0, 26.391245],
    },
    Seg::Line {
        start: [-28.0, -26.391245],
        end: [-28.0, 26.391245],
    },
];

const S4_SEGS: &[Seg] = &[
    Seg::Arc {
        center: [-8.0, -26.391245],
        start: [-25.5, -26.391245],
        end: [-24.424534, -32.431499],
        ccw: true,
    },
    Seg::Arc {
        center: [0.0, 0.0],
        start: [-24.424534, -32.431499],
        end: [24.424534, -32.431499],
        ccw: true,
    },
    Seg::Arc {
        center: [8.0, -26.391245],
        start: [24.424534, -32.431499],
        end: [25.5, -26.391245],
        ccw: true,
    },
    Seg::Arc {
        center: [8.0, 26.391245],
        start: [25.5, 26.391245],
        end: [24.424534, 32.431499],
        ccw: true,
    },
    Seg::Arc {
        center: [0.0, 0.0],
        start: [24.424534, 32.431499],
        end: [-24.424534, 32.431499],
        ccw: true,
    },
    Seg::Arc {
        center: [-8.0, 26.391245],
        start: [-24.424534, 32.431499],
        end: [-25.5, 26.391245],
        ccw: true,
    },
    Seg::Line {
        start: [-25.5, 26.391245],
        end: [-25.5, -26.391245],
    },
    Seg::Line {
        start: [25.5, -26.391245],
        end: [25.5, 26.391245],
    },
];

fn add_profile_sketch(world: &mut ApplicationWorld, origin_cm: [f64; 3], segs: &[Seg]) -> i64 {
    let owner = &mut world.app().owner;
    let client = Client::new(owner.document_host());
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(origin_cm.to_vec()),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, -1.0, 0.0]),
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
    let mut nodes: Vec<([f64; 2], Vec<u64>)> = Vec::new();
    let mut record = |pid: u64, xy: [f64; 2]| {
        if let Some((_, ids)) = nodes
            .iter_mut()
            .find(|(pos, _)| (pos[0] - xy[0]).abs() < 1e-5 && (pos[1] - xy[1]).abs() < 1e-5)
        {
            ids.push(pid);
        } else {
            nodes.push((xy, vec![pid]));
        }
    };
    for seg in segs {
        match *seg {
            Seg::Line { start, end } => {
                let res = client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: si,
                        kind: "line".into(),
                        points: Some(vec![
                            Some(vec![start[0] / 10.0, start[1] / 10.0]),
                            Some(vec![end[0] / 10.0, end[1] / 10.0]),
                        ]),
                        ..Default::default()
                    })
                    .unwrap();
                let pids = res.point_i_ds.unwrap();
                record(pids[0], start);
                record(pids[1], end);
            }
            Seg::Arc {
                center,
                start,
                end,
                ccw,
            } => {
                let res = client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: si,
                        kind: "arc".into(),
                        variant: "centerStartEnd".into(),
                        points: Some(vec![
                            Some(vec![center[0] / 10.0, center[1] / 10.0]),
                            Some(vec![start[0] / 10.0, start[1] / 10.0]),
                            Some(vec![end[0] / 10.0, end[1] / 10.0]),
                        ]),
                        ccw,
                        ..Default::default()
                    })
                    .unwrap();
                let pids = res.point_i_ds.unwrap();
                record(pids[0], center);
                record(pids[1], start);
                record(pids[2], end);
            }
        }
    }
    for (_, ids) in &nodes {
        for &other in &ids[1..] {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: si,
                    kind: "coincident".into(),
                    entities: Some(vec![ids[0], other]),
                    ..Default::default()
                })
                .unwrap();
        }
    }
    si
}

fn measure_unused_sketch_edits(world: &mut ApplicationWorld, label: &str) -> (usize, Vec<f64>) {
    let si = {
        let owner = &mut world.app().owner;
        let client = Client::new(owner.document_host());
        client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .unwrap()
            .sketch_index
    };
    world.pump(Vec::new());
    let builds_before = world.app().owner.face_mesh_builds();
    let mut times_s = Vec::with_capacity(4);
    for i in 0..4 {
        let start = Instant::now();
        {
            let owner = &mut world.app().owner;
            let client = Client::new(owner.document_host());
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: si,
                    kind: "line".into(),
                    points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![(i + 1) as f64, 1.0])]),
                    ..Default::default()
                })
                .unwrap();
        }
        world.pump(Vec::new());
        times_s.push(start.elapsed().as_secs_f64());
    }
    let builds_delta = world.app().owner.face_mesh_builds() - builds_before;
    eprintln!(
        "[#4210 perf] {label}: face_mesh_builds_delta={builds_delta}, add_sketch_entity_s={times_s:.4?}"
    );
    (builds_delta, times_s)
}

#[given("a new part document is open for sketch-edit latency regression")]
fn given_new_part_for_latency(world: &mut ApplicationWorld) {
    world.key(oblikovati_viewport::ViewportPhysicalKey::N, true);
    world.click_text("Standard metric part");
    world.expect_text("millimeters (mm)");
    world.click_text("Create");
    world.pump(Vec::new());
}

#[when("the user builds the three-feature piston with cylinder, join, and cut")]
fn when_build_three_feature_piston(world: &mut ApplicationWorld) {
    let t1 = Instant::now();
    {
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
        let args = serde_json::json!({
            "sketchIndex": 0, "profileIndex": 0, "distance": "23 mm", "operation": "new"
        });
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(args).unwrap(),
            })
            .unwrap();
    }
    world.pump(Vec::new());
    eprintln!(
        "[#4210 perf] feature 1 (cylinder): {:.3}s",
        t1.elapsed().as_secs_f64()
    );
    let (d1, ts1) = measure_unused_sketch_edits(world, "1 feature");

    let s3 = add_profile_sketch(world, [0.0, 0.0, 2.3], S3_SEGS);
    let t2 = Instant::now();
    {
        let owner = &mut world.app().owner;
        let client = Client::new(owner.document_host());
        let args = serde_json::json!({
            "sketchIndex": s3, "profileIndex": 0, "distance": "32 mm",
            "operation": "join", "direction": "negative"
        });
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(args).unwrap(),
            })
            .unwrap();
    }
    let t2_add = t2.elapsed().as_secs_f64();
    let t2_pump_start = Instant::now();
    world.pump(Vec::new());
    let t2_pump = t2_pump_start.elapsed().as_secs_f64();
    eprintln!("[#4210 perf] feature 2 (10-curve join): add={t2_add:.3}s, pump={t2_pump:.3}s");
    let (d2, ts2) = measure_unused_sketch_edits(world, "2 features");

    let s4 = add_profile_sketch(world, [0.0, 0.0, 5.5], S4_SEGS);
    let t3 = Instant::now();
    {
        let owner = &mut world.app().owner;
        let client = Client::new(owner.document_host());
        let args = serde_json::json!({
            "sketchIndex": s4, "profileIndex": 0, "distance": "8 mm",
            "operation": "cut", "direction": "negative"
        });
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(args).unwrap(),
            })
            .unwrap();
    }
    let t3_add = t3.elapsed().as_secs_f64();
    let t3_pump_start = Instant::now();
    world.pump(Vec::new());
    let t3_pump = t3_pump_start.elapsed().as_secs_f64();
    eprintln!("[#4210 perf] feature 3 (16-curve cut): add={t3_add:.3}s, pump={t3_pump:.3}s");
    let (d3, ts3) = measure_unused_sketch_edits(world, "3 features");

    let max_edit = ts1
        .into_iter()
        .chain(ts2)
        .chain(ts3)
        .fold(0.0_f64, f64::max);
    LATENCY_METRICS.with(|cell| *cell.borrow_mut() = (d1 + d2 + d3, max_edit));
}

#[when("the user adds four lines to an unrelated sketch after each feature")]
fn when_adds_four_lines(_world: &mut ApplicationWorld) {}

#[then("every unrelated sketch edit avoids rebuilding or remeshing existing solids")]
fn then_no_remeshing(_world: &mut ApplicationWorld) {
    let delta = LATENCY_METRICS.with(|cell| cell.borrow().0);
    assert_eq!(
        delta, 0,
        "unrelated sketch edits must not rebuild or re-mesh solids"
    );
}

#[then("every unrelated sketch edit stays within the latency budget")]
fn then_within_latency_budget(_world: &mut ApplicationWorld) {
    let max_s = LATENCY_METRICS.with(|cell| cell.borrow().1);
    // Issue #4210 criterion 1: < 0.2 s on optimized builds; allow 0.5 s in debug builds.
    let budget = if cfg!(debug_assertions) { 0.5 } else { 0.2 };
    assert!(
        max_s < budget,
        "unrelated sketch edit took {max_s:.3}s, exceeding {budget:.3}s budget"
    );
}

#[test]
fn sketch_edit_latency_after_three_features_cucumber_scenario() {
    use cucumber::WriterExt as _;
    use cucumber::writer;
    let feature_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/solid-model/extrusion/sketch_edit_latency.feature");
    std::thread::Builder::new()
        .name("sketch-edit-latency".into())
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
