// SPDX-License-Identifier: GPL-2.0-only
//! Placement, crops, density, colors, and picks of the attached scans.

use crate::PartDocument;
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

/// Ten points at x = 0 to 9 cm; the intensity goes up and the color is red.
fn part_with_row() -> PartDocument {
    let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part");
    let rows = (0..10).map(|x| format!("{} 0 0 {x} 255 0 0\n", x * 10));
    let text: String = rows.collect();
    part.attach_point_cloud("Row", "row.xyz", text.into_bytes())
        .unwrap();
    part
}

fn edit(part: &mut PartDocument, method: &str, args: Value) -> Result<Value, String> {
    let method = format!("pointClouds.{method}");
    let reply = part.edit_point_clouds(&method, &args.to_string()).unwrap();
    let reply = reply.map_err(|cause| cause.to_string())?;
    Ok(serde_json::from_str(&reply).unwrap())
}

fn query(part: &PartDocument, method: &str, args: Value) -> Value {
    let method = format!("pointClouds.{method}");
    let reply = part.query_point_clouds(&method, &args.to_string()).unwrap();
    serde_json::from_str(&reply.unwrap()).unwrap()
}

fn shown(part: &PartDocument) -> Vec<([f64; 3], [u8; 3])> {
    let mut points = Vec::new();
    part.draw_point_clouds(&mut |at, color| points.push((at, color)));
    points
}

fn crop(part: &mut PartDocument, from: f64, to: f64) -> Value {
    let point = |x: f64, side: f64| json!([x, side, side]);
    let args = json!({"cloud": "Row", "min": point(to, 1.), "max": point(from, -1.)});
    edit(part, "addCrop", args).unwrap()
}

#[test]
fn a_cloud_gets_a_free_name_and_a_used_name_is_refused() {
    let mut part = part_with_row();
    let names = ["", "Cloud2", ""].map(|name| {
        let info = part.attach_point_cloud(name, "a.xyz", b"0 0 0".to_vec());
        info.unwrap().name
    });
    assert_eq!(names, ["Cloud1", "Cloud2", "Cloud3"]);
    let refusal = part
        .attach_point_cloud("Row", "a.xyz", b"0 0 0".to_vec())
        .unwrap_err();
    assert!(refusal.to_string().contains("\"Row\""), "{refusal}");
}

#[test]
fn the_active_crops_show_the_points_in_any_of_them() {
    let mut part = part_with_row();
    let first = crop(&mut part, -0.5, 1.5);
    assert_eq!(
        (&first["crop"], &first["min"][0]),
        (&json!("Crop1"), &json!(-0.5))
    );
    assert_eq!(crop(&mut part, 7.5, 9.5)["crop"], "Crop2");
    let row = json!({"name": "Row"});
    assert_eq!(query(&part, "get", row.clone())["displayedPointCount"], 4);
    let off = json!({"cloud": "Row", "crop": "Crop1", "active": false});
    edit(&mut part, "setCropActive", off).unwrap();
    let places: Vec<f64> = shown(&part).iter().map(|(at, _)| at[0]).collect();
    assert_eq!(places, [8., 9.]);
    edit(
        &mut part,
        "deleteCrop",
        json!({"cloud": "Row", "crop": "Crop1"}),
    )
    .unwrap();
    assert_eq!(crop(&mut part, 0., 0.)["crop"], "Crop1");
    let nearest = json!({"cloud": "Row", "point": [5.1, 0, 0]});
    assert_eq!(query(&part, "nearestPoint", nearest)["point"][0], 5.0);
}

#[test]
fn the_density_selects_points_over_the_full_scan() {
    let mut part = part_with_row();
    let few = json!({"name": "Row", "maximumPointCount": 5});
    assert_eq!(
        edit(&mut part, "setDensity", few).unwrap()["displayedPointCount"],
        5
    );
    let places: Vec<f64> = shown(&part).iter().map(|(at, _)| at[0]).collect();
    assert_eq!(places, [1., 3., 5., 7., 9.]);
    let negative = json!({"name": "Row", "maximumPointCount": -1});
    assert!(
        edit(&mut part, "setDensity", negative)
            .unwrap_err()
            .contains("-1")
    );
}

#[test]
fn each_display_mode_has_its_colors() {
    let mut part = part_with_row();
    assert!(shown(&part).iter().all(|(_, color)| *color == [255, 0, 0]));
    let mode = |mode: &str| json!({"name": "Row", "displayMode": mode});
    edit(&mut part, "setDisplayMode", mode("intensity")).unwrap();
    let points = shown(&part);
    assert_eq!((points[0].1, points[9].1), ([40; 3], [255; 3]));
    assert!(points.windows(2).all(|pair| pair[0].1 < pair[1].1));
    edit(&mut part, "setDisplayMode", mode("default")).unwrap();
    assert!(shown(&part).iter().all(|(_, color)| *color == [184; 3]));
    assert!(
        edit(&mut part, "setDisplayMode", mode("heat"))
            .unwrap_err()
            .contains("heat")
    );
}

#[test]
fn the_placement_goes_to_the_model_and_back() {
    let mut part = part_with_row();
    edit(&mut part, "setScale", json!({"name": "Row", "scale": 2})).unwrap();
    let cells = [0, -1, 0, 1, 1, 0, 0, 2, 0, 0, 1, 3, 0, 0, 0, 1];
    let turned = json!({"name": "Row", "transform": cells});
    edit(&mut part, "setTransform", turned).unwrap();
    let ask = |x: f64, y: f64, z: f64| json!({"name": "Row", "point": [x, y, z]});
    let there = query(&part, "toModelSpace", ask(1., 2., 3.));
    assert_eq!(there["point"], json!([-3.0, 4.0, 9.0]));
    let back = query(&part, "fromModelSpace", ask(-3., 4., 9.));
    assert_eq!(
        (&back["point"], &back["ok"]),
        (&json!([1.0, 2.0, 3.0]), &json!(true))
    );
    for scale in [0., -1.] {
        let args = json!({"name": "Row", "scale": scale});
        assert!(
            edit(&mut part, "setScale", args)
                .unwrap_err()
                .contains("larger than zero")
        );
    }
}

#[test]
fn a_pick_gives_the_first_shown_point_in_the_visible_part_of_the_line() {
    let mut part = part_with_row();
    let line = [[-5., 0.05, 0.], [1., 0., 0.]];
    let pick = |part: &PartDocument, span: [f64; 2], radius: f64| {
        let hit = part.pick_point_cloud(line, &[(span, false)], [radius, 0.]);
        hit.map(|(event, distance)| (event.point_indices.unwrap()[0], distance))
    };
    assert_eq!(pick(&part, [0., 99.], 0.1), Some((0, 5.)));
    assert_eq!(pick(&part, [7.5, 99.], 0.1), Some((3, 8.)));
    assert_eq!(pick(&part, [0., 99.], 0.01), None);
    crop(&mut part, 5.5, 9.5);
    assert_eq!(pick(&part, [0., 99.], 0.1), Some((6, 11.)));
    edit(
        &mut part,
        "setVisible",
        json!({"name": "Row", "visible": false}),
    )
    .unwrap();
    assert_eq!(pick(&part, [0., 99.], 0.1), None);
    assert!(shown(&part).is_empty());
}

#[test]
fn points_on_one_line_have_no_plane() {
    let part = part_with_row();
    let refusal = part.point_cloud_plane("Row").unwrap_err().to_string();
    assert!(refusal.contains("not on one line"), "{refusal}");
}

#[test]
fn the_stamp_changes_only_with_the_clouds() {
    let mut part = part_with_row();
    let before = part.point_cloud_stamp().unwrap();
    let generation = part.generation();
    assert_eq!(
        edit(&mut part, "delete", json!({"name": "None"})).unwrap()["deleted"],
        false
    );
    assert_eq!(part.generation(), generation);
    part.mark_mutated();
    assert!(std::sync::Arc::ptr_eq(
        &before,
        &part.point_cloud_stamp().unwrap()
    ));
    edit(&mut part, "setScale", json!({"name": "Row", "scale": 3})).unwrap();
    assert!(!std::sync::Arc::ptr_eq(
        &before,
        &part.point_cloud_stamp().unwrap()
    ));
    edit(&mut part, "delete", json!({"name": "Row"})).unwrap();
    assert!(part.point_cloud_stamp().is_none());
}
