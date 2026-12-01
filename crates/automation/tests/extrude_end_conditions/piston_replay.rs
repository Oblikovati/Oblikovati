// SPDX-License-Identifier: GPL-2.0-only
//! Direct piston replay verification using source feature definitions (no depth search, #4228).
use super::fixture::Fixture;
use oblikovati_api::wire::{
    AddConstraintArgs, AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs, SketchArgs,
};
use serde_json::{Value, json};
use std::{collections::HashMap, path::Path};

fn map_axes(v: &[f64]) -> [f64; 3] {
    [v[0], v[2], -v[1]]
}

fn reflect(v: [f64; 3], n: [f64; 3]) -> [f64; 3] {
    let d = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
    [
        v[0] - 2.0 * d * n[0],
        v[1] - 2.0 * d * n[1],
        v[2] - 2.0 * d * n[2],
    ]
}

fn build_piston_sketch(
    fx: &mut Fixture,
    sk: &Value,
    mirror_normal: Option<[f64; 3]>,
) -> Option<(i64, usize)> {
    let fr = sk.get("frame")?;
    let parse3 = |k: &str| -> [f64; 3] {
        let a: Vec<f64> = fr[k]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .collect();
        map_axes(&a)
    };
    let (mut o, mut x, mut y) = (parse3("O"), parse3("X"), parse3("Y"));
    if let Some(n) = mirror_normal {
        o = reflect(o, n);
        x = reflect(x, n);
        y = reflect(y, n);
    }
    let wp = fx
        .client()
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(o.to_vec()),
            x_axis: Some(x.to_vec()),
            y_axis: Some(y.to_vec()),
            ..Default::default()
        })
        .ok()?;
    let sk_res = fx
        .client()
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .ok()?;
    let si = sk_res.sketch_index;
    let mut nodes: Vec<([f64; 2], Vec<u64>)> = Vec::new();
    let mut keep = |pid: u64, xy: [f64; 2]| {
        for (p, ids) in &mut nodes {
            if (p[0] - xy[0]).abs() < 1e-5 && (p[1] - xy[1]).abs() < 1e-5 {
                ids.push(pid);
                return;
            }
        }
        nodes.push((xy, vec![pid]));
    };
    for seg in sk["segs"].as_array()? {
        let k = seg["k"].as_str()?;
        let cons = seg.get("c").and_then(Value::as_bool).unwrap_or(false);
        let pt = |key: &str| -> [f64; 2] {
            let a = seg[key].as_array().unwrap();
            [a[0].as_f64().unwrap(), a[1].as_f64().unwrap()]
        };
        match k {
            "line" => {
                let (p, q) = (pt("p"), pt("q"));
                if let Ok(r) = fx.client().sketch().add_entity(&AddSketchEntityArgs {
                    sketch_index: si,
                    kind: "line".into(),
                    points: Some(vec![Some(p.to_vec()), Some(q.to_vec())]),
                    construction: cons,
                    ..Default::default()
                }) && let Some(pids) = r.point_i_ds
                    && pids.len() >= 2
                {
                    keep(pids[0], p);
                    keep(pids[1], q);
                }
            }
            "arc" => {
                let (p, q, c0) = (pt("p"), pt("q"), pt("c0"));
                if (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6 {
                    let rad = (p[0] - c0[0]).hypot(p[1] - c0[1]);
                    if let Ok(r) = fx.client().sketch().add_entity(&AddSketchEntityArgs {
                        sketch_index: si,
                        kind: "circle".into(),
                        points: Some(vec![Some(c0.to_vec())]),
                        radius: format!("{rad:.6} mm"),
                        construction: cons,
                        ..Default::default()
                    }) && let Some(pids) = r.point_i_ds
                        && !pids.is_empty()
                    {
                        keep(pids[0], c0);
                    }
                } else if let Ok(r) = fx.client().sketch().add_entity(&AddSketchEntityArgs {
                    sketch_index: si,
                    kind: "arc".into(),
                    variant: "centerStartEnd".into(),
                    points: Some(vec![Some(c0.to_vec()), Some(p.to_vec()), Some(q.to_vec())]),
                    ccw: seg["ccw"].as_i64() == Some(1),
                    construction: cons,
                    ..Default::default()
                }) && let Some(pids) = r.point_i_ds
                    && pids.len() >= 3
                {
                    keep(pids[0], c0);
                    keep(pids[1], p);
                    keep(pids[2], q);
                }
            }
            "circle" => {
                let c0 = pt("c0");
                let rad = seg["r"].as_f64().unwrap();
                if let Ok(r) = fx.client().sketch().add_entity(&AddSketchEntityArgs {
                    sketch_index: si,
                    kind: "circle".into(),
                    points: Some(vec![Some(c0.to_vec())]),
                    radius: format!("{rad:.6} mm"),
                    construction: cons,
                    ..Default::default()
                }) && let Some(pids) = r.point_i_ds
                    && !pids.is_empty()
                {
                    keep(pids[0], c0);
                }
            }
            _ => {}
        }
    }
    for (_, ids) in &nodes {
        for &other in ids.iter().skip(1) {
            let _ = fx.client().constrain().add(&AddConstraintArgs {
                sketch_index: si,
                kind: "coincident".into(),
                entities: Some(vec![ids[0], other]),
                ..Default::default()
            });
        }
    }
    let profs = fx
        .client()
        .sketch()
        .profiles(&SketchArgs {
            sketch_index: si,
            ..Default::default()
        })
        .ok()
        .map(|r| r.profiles.unwrap_or_default().len())
        .unwrap_or(0);
    Some((si, profs))
}

#[test]
fn piston_source_definitions_first_stage_replays_without_volume_search() {
    let base = Path::new("/mnt/vininas-projects/MCAD-Scenarios/demo/motor/scripts");
    let dump_path = base.join("sw_dump.json");
    if !dump_path.exists() {
        return;
    }
    let dump: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(&dump_path).unwrap()).unwrap();
    let vols: HashMap<String, Value> =
        serde_json::from_str(&std::fs::read_to_string(base.join("sw_volumes.json")).unwrap())
            .unwrap();
    let sk_map: HashMap<String, &Value> = dump
        .iter()
        .filter(|o| o["kind"] == "sketch")
        .map(|o| (o["name"].as_str().unwrap().to_owned(), o))
        .collect();

    let mut fx = Fixture::new();
    let mut last_vol = 0.0_f64;
    let mut check_feature = |fx: &mut Fixture, name: &str, args: Value| {
        let res = fx
            .extrude(args)
            .unwrap_or_else(|e| panic!("piston feature {name} failed: {e}"));
        let id = res["id"].as_u64().unwrap();
        let vol = fx.volume_cm3(id);
        let sw_delta = vols[name]["delta"].as_f64().unwrap();
        let got_delta = vol - last_vol;
        let tol = (0.02 * sw_delta.abs()).max(0.25);
        assert!(
            (got_delta - sw_delta).abs() <= tol,
            "{name}: got delta {got_delta:+.3} vs SW {sw_delta:+.3} (vol {last_vol:.3} -> {vol:.3})"
        );
        last_vol = vol;
    };

    // 1. Estrusione1: blind 23 mm (Schizzo1, positive Z) -> +134.225 cm^3.
    let (s1, _) = build_piston_sketch(&mut fx, sk_map["Schizzo1"], None).unwrap();
    check_feature(
        &mut fx,
        "Estrusione1",
        json!({ "sketchIndex": s1, "profileIndex": 0, "operation": "new", "extent": "blind", "distance": "23 mm", "direction": "positive" }),
    );

    // 2. Estrusione2: offset-from-surface (from top face at z=23, offset 32 mm reverse -> z=55 mm!) -> +142.422 cm^3.
    let (s3, p3) = build_piston_sketch(&mut fx, sk_map["Schizzo3"], None).unwrap();
    let idx3: Vec<usize> = (0..p3).collect();
    check_feature(
        &mut fx,
        "Estrusione2",
        json!({
            "sketchIndex": s3,
            "profileIndices": idx3,
            "operation": "join",
            "direction": "negative",
            "extent": "offset-from-surface",
            "offset": "32 mm",
            "reverseOffset": true,
            "toFaceGeom": { "point": [0.0, 0.0, 23.0], "normal": [0.0, 0.0, 1.0] },
        }),
    );

    // 3. Taglio-Estrusione1: offset-from-surface 8 mm from z=0 bottom plane (stops at z=8 mm, depth 47 mm) -> -180.631 cm^3.
    let (s4, p4) = build_piston_sketch(&mut fx, sk_map["Schizzo4"], None).unwrap();
    let idx4: Vec<usize> = (0..p4).collect();
    check_feature(
        &mut fx,
        "Taglio-Estrusione1",
        json!({
            "sketchIndex": s4,
            "profileIndices": idx4,
            "operation": "cut",
            "direction": "positive",
            "extent": "offset-from-surface",
            "offset": "8 mm",
            "toFaceGeom": { "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, -1.0] },
        }),
    );
}
