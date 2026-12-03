// SPDX-License-Identifier: GPL-2.0-only
use crate::drawing_api_extended::helpers::drawing_workspace;
use oblikovati_api::{
    client::Client,
    json::EmptyObject,
    wire::{
        AddBalloonArgs, AddBendNoteArgs, AddCenterMarksArgs, AddChamferNoteArgs, AddCoGMarkerArgs,
        AddDrawingSketchArgs, AddDrawingSketchEntityArgs, AddHatchRegionArgs, AddHoleNotesArgs,
        AddHoleTableArgs, AddPartsListArgs,
    },
};
use oblikovati_automation::FileHost;

#[test]
fn extended_drawing_annotations_and_sketches_workflow() {
    let (mut files, mut guids) = drawing_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let anns = client.drawing_annotations();

    let cog = anns
        .add_co_g_marker(&AddCoGMarkerArgs {
            name: "CG".into(),
            view_name: "FRONT".into(),
        })
        .expect("addCoG");
    assert_eq!(cog.annotation.kind, "cog");

    let marks = anns
        .add_center_marks(&AddCenterMarksArgs {
            view_name: "FRONT".into(),
        })
        .expect("addCenterMarks");
    assert_eq!(marks.annotations.as_ref().map_or(0, Vec::len), 1);

    let pl = anns
        .add_parts_list(&AddPartsListArgs {
            name: "PL".into(),
            xmm: 40.0,
            ymm: 260.0,
        })
        .expect("addPartsList");
    assert_eq!(
        (pl.annotation.kind.as_str(), pl.annotation.row_count),
        ("partsList", 1)
    );

    let bal = anns
        .add_balloon(&AddBalloonArgs {
            name: "B1".into(),
            xmm: 100.0,
            ymm: 200.0,
            item: 3,
            leader_xmm: 120.0,
            leader_ymm: 180.0,
        })
        .expect("addBalloon");
    assert_eq!(
        (bal.annotation.kind.as_str(), bal.annotation.tag.as_str()),
        ("balloon", "3")
    );

    let ht = anns
        .add_hole_table(&AddHoleTableArgs {
            name: "HT".into(),
            view_name: "FRONT".into(),
            xmm: 220.0,
            ymm: 240.0,
        })
        .expect("addHoleTable");
    assert_eq!(ht.annotation.kind, "holeTable");

    let hn = anns
        .add_hole_notes(&AddHoleNotesArgs {
            name: "HN".into(),
            view_name: "FRONT".into(),
            quantity: "combined".into(),
            format: "{n}x Ø{d}".into(),
        })
        .expect("addHoleNotes");
    assert_eq!(hn.annotation.kind, "holeNote");

    let ch = anns
        .add_chamfer_note(&AddChamferNoteArgs {
            name: "CH".into(),
            view_name: "FRONT".into(),
            edge_a: "01".into(),
            edge_b: "02".into(),
        })
        .expect("addChamferNote");
    assert_eq!(ch.annotation.kind, "chamferNote");

    let bn = anns
        .add_bend_note(&AddBendNoteArgs {
            name: "BN".into(),
            view_name: "FRONT".into(),
            bend_edge: "03".into(),
        })
        .expect("addBendNote");
    assert_eq!(bn.annotation.kind, "bendNote");

    let listed = anns.list(&EmptyObject {}).expect("list annotations");
    assert_eq!(listed.annotations.as_ref().map_or(0, Vec::len), 8);

    let sketches = client.drawing_sketches();
    let s1 = sketches
        .add(&AddDrawingSketchArgs { name: "S1".into() })
        .expect("add sketch");
    assert_eq!(s1.sketch.name, "S1");

    let _ = sketches
        .add_entity(&AddDrawingSketchEntityArgs {
            sketch_name: "S1".into(),
            kind: "rectangle".into(),
            points: Some(vec![[10., 20.], [60., 50.]]),
            radius: 0.0,
        })
        .expect("rect");
    let c = sketches
        .add_entity(&AddDrawingSketchEntityArgs {
            sketch_name: "S1".into(),
            kind: "circle".into(),
            points: Some(vec![[100., 100.]]),
            radius: 12.0,
        })
        .expect("circle");
    assert!(c.sketch.entity_count == 2 && c.sketch.curve_count >= 12);

    let h = sketches
        .add_hatch_region(&AddHatchRegionArgs {
            sketch_name: "S1".into(),
            xmm: 100.0,
            ymm: 100.0,
            width_mm: 60.0,
            height_mm: 40.0,
            pattern: "cross".into(),
            scale_mm: 5.0,
        })
        .expect("hatch");
    assert!(h.sketch.curve_count > c.sketch.curve_count);

    let list = sketches.list(&EmptyObject {}).expect("list sketches");
    assert_eq!(list.sketches.as_ref().map_or(0, Vec::len), 1);
}
