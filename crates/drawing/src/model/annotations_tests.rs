// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral unit tests for revision clouds, GD&T frames, surface textures, datums, notes, markup, and text notes.
use super::dimension::{DrawingDimensionDefinition, DrawingDimensionKind};
use super::general_table::DrawingGeneralTableDefinition;
use super::leader_text::DrawingLeaderTextDefinition;
use super::ordinate_dimension::{
    DrawingOrdinateAxis, DrawingOrdinateDimension, DrawingOrdinateOrigin,
};
use super::text_note::{
    DrawingTextNoteDefinition, DrawingTextStyleRun, apply_style_to_char_range,
    resolve_sheet_tokens, sync_runs_with_text,
};
use super::{
    DrawingAnnotationDefinition, DrawingBaseViewDefinition, DrawingDocument,
    DrawingMarkupAnnotation, DrawingMarkupKind, parse_geometric_characteristic,
    parse_material_removal,
};
use oblikovati_api::types::{
    BASE_VIEW_FRONT, CHARACTERISTIC_ANGULARITY, CHARACTERISTIC_AXIALITY,
    CHARACTERISTIC_AXIS_INTERSECTION, CHARACTERISTIC_CIRCULAR_RUNOUT,
    CHARACTERISTIC_CIRCULAR_RUNOUT_FILLED, CHARACTERISTIC_CIRCULARITY,
    CHARACTERISTIC_CONCENTRICITY, CHARACTERISTIC_CYLINDRICITY, CHARACTERISTIC_FLATNESS,
    CHARACTERISTIC_PARALLEL_PROFILE, CHARACTERISTIC_PARALLELISM, CHARACTERISTIC_PERPENDICULARITY,
    CHARACTERISTIC_POSITION, CHARACTERISTIC_PROFILE_OF_A_SECTION,
    CHARACTERISTIC_PROFILE_OF_ANY_LINE, CHARACTERISTIC_PROFILE_OF_ANY_SURFACE,
    CHARACTERISTIC_STRAIGHTNESS, CHARACTERISTIC_SYMMETRY, CHARACTERISTIC_TOTAL_RUNOUT,
    CHARACTERISTIC_TOTAL_RUNOUT_FILLED, GeometricCharacteristic, MATERIAL_REMOVAL_ANY,
    MATERIAL_REMOVAL_PROHIBITED, MATERIAL_REMOVAL_REQUIRED, MaterialRemoval,
};

fn assert_pt_near(actual: [f64; 2], expected: [f64; 2]) {
    assert!(
        (actual[0] - expected[0]).abs() < 1e-6 && (actual[1] - expected[1]).abs() < 1e-6,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn revision_cloud_geometry_clipping_lod_and_validation() {
    let mut doc = DrawingDocument::new();
    let cloud = doc
        .add_revision_cloud("Cloud1", [40.0, 50.0], [24.0, 12.0], "REV-B")
        .unwrap();
    let pres = cloud.revision_cloud_presentation().unwrap();
    assert_eq!((pres.tag, pres.curve_count()), ("REV-B", 72));
    assert_pt_near(pres.label_center_mm(), [52.0, 68.0]);

    let full = pres.visible_segments([420.0, 297.0], 0.3);
    assert_eq!(full.len(), 72);
    // Coarse zoom collapses each of the 4 edges to a straight segment; partial sheet clips scallops.
    assert_eq!(pres.visible_segments([420.0, 297.0], 20.0).len(), 4);
    let clipped = pres.visible_segments([52.0, 56.0], 0.3);
    assert!(!clipped.is_empty() && clipped.len() < full.len());

    // Tiny cloud (< 6mm) clamps to 1 scallop per edge (24 segments) and allows empty tag.
    let tiny = doc
        .add_revision_cloud("Cloud1", [10.0, 10.0], [2.0, 2.0], "")
        .unwrap();
    assert_ne!(tiny.name(), "Cloud1");
    assert_eq!(
        tiny.revision_cloud_presentation().unwrap().curve_count(),
        24
    );

    let note = doc.add_note("N", [5.0, 5.0], "ok", [0.0, 0.0]).unwrap();
    assert!(note.revision_cloud_presentation().is_none());
    doc.remove_annotation(0, "Cloud1").unwrap();
    assert!(doc.remove_annotation(0, "Cloud1").is_err());

    for (name, origin, size, tag) in [
        ("BadW", [0.0, 0.0], [0.0, 10.0], ""),
        ("BadH", [0.0, 0.0], [10.0, -2.0], ""),
        ("BadInf", [f64::INFINITY, 0.0], [10.0, 10.0], ""),
        ("Huge", [0.0, 0.0], [1e20, 10.0], ""),
        ("BadTag", [0.0, 0.0], [10.0, 10.0], "A\0B"),
    ] {
        assert!(doc.add_revision_cloud(name, origin, size, tag).is_err());
    }
}

#[test]
fn feature_control_frame_parsing_presentation_and_validation() {
    for (spelling, expected) in [
        ("straightness", CHARACTERISTIC_STRAIGHTNESS),
        ("flatness", CHARACTERISTIC_FLATNESS),
        ("circularity", CHARACTERISTIC_CIRCULARITY),
        ("profileOfAnyLine", CHARACTERISTIC_PROFILE_OF_ANY_LINE),
        ("profileOfAnySurface", CHARACTERISTIC_PROFILE_OF_ANY_SURFACE),
        ("angularity", CHARACTERISTIC_ANGULARITY),
        ("perpendicularity", CHARACTERISTIC_PERPENDICULARITY),
        ("parallelism", CHARACTERISTIC_PARALLELISM),
        ("position", CHARACTERISTIC_POSITION),
        ("concentricity", CHARACTERISTIC_CONCENTRICITY),
        ("circularRunout", CHARACTERISTIC_CIRCULAR_RUNOUT),
        ("symmetry", CHARACTERISTIC_SYMMETRY),
        ("totalRunout", CHARACTERISTIC_TOTAL_RUNOUT),
        ("cylindricity", CHARACTERISTIC_CYLINDRICITY),
        ("parallelProfile", CHARACTERISTIC_PARALLEL_PROFILE),
        ("axisIntersection", CHARACTERISTIC_AXIS_INTERSECTION),
        (
            "circularRunoutFilled",
            CHARACTERISTIC_CIRCULAR_RUNOUT_FILLED,
        ),
        ("totalRunoutFilled", CHARACTERISTIC_TOTAL_RUNOUT_FILLED),
        ("profileOfASection", CHARACTERISTIC_PROFILE_OF_A_SECTION),
        ("axiality", CHARACTERISTIC_AXIALITY),
    ] {
        assert_eq!(parse_geometric_characteristic(spelling).unwrap(), expected);
    }
    assert!(parse_geometric_characteristic("unknownGdt").is_err());

    let mut doc = DrawingDocument::new();
    let pos = doc
        .add_feature_control_frame(
            "FCF1",
            [40.0, 80.0],
            CHARACTERISTIC_POSITION,
            "0.2",
            vec!["A".into(), "B-C".into()],
        )
        .unwrap();
    let pres = pos.authored_table_presentation().unwrap();
    let labels: Vec<&str> = pres.labels.iter().map(|l| l.text.as_str()).collect();
    assert_eq!((pres.row_count, pres.lines.len()), (0, 33)); // 7 grid + 26 position glyph strokes
    assert_eq!(labels, ["", "0.2", "A", "B-C"]);
    assert!((pres.labels[3].cell_size[0] - (6.0 + 2.0 * 2.4)).abs() < 1e-6);

    for (ch, expected_text) in [
        (CHARACTERISTIC_CYLINDRICITY, "CYL"),
        (CHARACTERISTIC_PROFILE_OF_ANY_LINE, "PROL"),
        (CHARACTERISTIC_PROFILE_OF_ANY_SURFACE, "PROS"),
        (CHARACTERISTIC_SYMMETRY, "SYM"),
        (CHARACTERISTIC_CIRCULAR_RUNOUT, "RUN"),
        (CHARACTERISTIC_TOTAL_RUNOUT, "TRUN"),
        (CHARACTERISTIC_AXIALITY, "GD&T"),
    ] {
        let fcf = doc
            .add_feature_control_frame("FCF", [10.0, 10.0], ch, "0.05", vec![])
            .unwrap();
        assert_eq!(
            fcf.authored_table_presentation().unwrap().labels[0].text,
            expected_text
        );
    }

    for (name, ch, tol, datums) in [
        ("BadEnum", GeometricCharacteristic(9999), "0.1", vec![]),
        ("BadTol", CHARACTERISTIC_FLATNESS, " ", vec![]),
        (
            "BadDatum",
            CHARACTERISTIC_FLATNESS,
            "0.1",
            vec!["A\0".into()],
        ),
    ] {
        assert!(
            doc.add_feature_control_frame(name, [0.0, 0.0], ch, tol, datums)
                .is_err()
        );
    }
}

#[test]
fn surface_texture_and_datum_feature_presentations_and_validation() {
    for (s, expected) in [
        ("any", MATERIAL_REMOVAL_ANY),
        ("", MATERIAL_REMOVAL_ANY),
        ("required", MATERIAL_REMOVAL_REQUIRED),
        ("prohibited", MATERIAL_REMOVAL_PROHIBITED),
    ] {
        assert_eq!(parse_material_removal(s).unwrap(), expected);
    }
    assert!(parse_material_removal("machined").is_err());

    let mut doc = DrawingDocument::new();
    let any_sf = doc
        .add_surface_texture("SF1", [20.0, 30.0], "Ra 3.2", MATERIAL_REMOVAL_ANY)
        .unwrap();
    let req_sf = doc
        .add_surface_texture("SF2", [20.0, 30.0], "Ra 1.6", MATERIAL_REMOVAL_REQUIRED)
        .unwrap();
    let pro_sf = doc
        .add_surface_texture("SF3", [20.0, 30.0], "", MATERIAL_REMOVAL_PROHIBITED)
        .unwrap();

    let p_any = any_sf.surface_texture_presentation().unwrap();
    assert_eq!((p_any.roughness, p_any.segments_mm.len()), ("Ra 3.2", 3));
    assert_pt_near(p_any.text_center_mm, [31.0, 41.2]);
    assert_eq!(
        req_sf
            .surface_texture_presentation()
            .unwrap()
            .segments_mm
            .len(),
        4
    );
    assert_eq!(
        pro_sf
            .surface_texture_presentation()
            .unwrap()
            .segments_mm
            .len(),
        27
    );

    assert!(
        doc.add_surface_texture("Bad1", [0.0, 0.0], "Ra 1", MaterialRemoval(9999))
            .is_err()
    );
    assert!(
        doc.add_surface_texture("Bad2", [0.0, 0.0], "Ra\0x", MATERIAL_REMOVAL_ANY)
            .is_err()
    );

    let datum = doc.add_datum_feature("DatumA", [30.0, 80.0], "A").unwrap();
    let dp = datum.datum_feature_presentation().unwrap();
    assert_eq!(
        (dp.letter, dp.frame_and_stem_mm.len(), dp.curve_count()),
        ("A", 5, 10)
    );
    assert_pt_near(dp.text_center_mm, [34.0, 76.0]);
    assert_eq!(dp.triangle_mm, [[34.0, 68.0], [36.5, 63.0], [31.5, 63.0]]);
    assert!(datum.surface_texture_presentation().is_none());
    assert!(any_sf.datum_feature_presentation().is_none());
    assert!(doc.add_datum_feature("BadDatum", [0.0, 0.0], " ").is_err());
    assert!(
        doc.add_datum_feature("NulDatum", [0.0, 0.0], "A\0")
            .is_err()
    );
}

#[test]
fn notes_markup_and_annotation_validation_branches() {
    let mut doc = DrawingDocument::new();
    let plain = doc
        .add_note("Note1", [50.0, 60.0], "Deburr edges", [0.0, 0.0])
        .unwrap();
    let p_plain = plain.note_presentation().unwrap();
    assert_eq!(p_plain.text, "Deburr edges");
    assert!(p_plain.leader_segments_mm.is_empty());

    let leader = doc
        .add_note("", [50.0, 60.0], "Chamfer", [20.0, 20.0])
        .unwrap();
    assert_eq!(leader.name(), "NOTE:2");
    assert_eq!(
        leader.note_presentation().unwrap().leader_segments_mm.len(),
        3
    );

    // Coincident anchor and non-zero leader target produces shaft only (no arrowhead).
    let coincident = doc
        .add_note("Note1", [25.0, 25.0], "Zero len", [25.0, 25.0])
        .unwrap();
    assert!(coincident.name().starts_with("NOTE:"));
    assert_eq!(
        coincident
            .note_presentation()
            .unwrap()
            .leader_segments_mm
            .len(),
        1
    );
    assert!(
        doc.add_note("BadNote", [0.0, 0.0], " ", [0.0, 0.0])
            .is_err()
    );
    assert!(
        doc.add_note("InfLeader", [0.0, 0.0], "ok", [f64::NAN, 0.0])
            .is_err()
    );

    for (kind, wire) in [
        (DrawingMarkupKind::CoG, "cog"),
        (DrawingMarkupKind::CenterMark, "centerMark"),
        (DrawingMarkupKind::Balloon, "balloon"),
        (DrawingMarkupKind::HoleTable, "holeTable"),
        (DrawingMarkupKind::HoleNotes, "holeNote"),
        (DrawingMarkupKind::ChamferNote, "chamferNote"),
        (DrawingMarkupKind::BendNote, "bendNote"),
    ] {
        assert_eq!(kind.wire_spelling(), wire);
    }
    let markup = DrawingMarkupAnnotation {
        name: "B1".into(),
        kind: DrawingMarkupKind::Balloon,
        view_name: "VIEW1".into(),
        position_mm: [10.0, 20.0],
        leader_mm: [5.0, 5.0],
        tag: "1".into(),
        item: 1,
        curve_count: 1,
        row_count: 0,
        thread_count: 0,
    };
    let markup_ann = DrawingAnnotationDefinition::Markup(Box::new(markup.clone()));
    assert_eq!(
        (markup_ann.name(), markup_ann.requires_model()),
        ("B1", false)
    );
    assert!(markup_ann.note_presentation().is_none());
    doc.add_annotation_definition(0, markup_ann.clone())
        .unwrap();
    assert!(doc.add_annotation_definition(0, markup_ann).is_err()); // duplicate name

    let mut bad_markup = markup.clone();
    bad_markup.position_mm = [f64::INFINITY, 0.0];
    assert!(bad_markup.validate().is_err());
    let mut nul_markup = markup;
    nul_markup.tag = "x\0y".into();
    assert!(nul_markup.validate().is_err());

    // Recipe default validation and name/validate across remaining annotation variants.
    let mut bad_default = plain.clone();
    if let DrawingAnnotationDefinition::Note { characteristic, .. } = &mut bad_default {
        *characteristic = Some("invalid".into());
    }
    assert!(bad_default.validate().is_err());
    let mut ok_default = plain;
    if let DrawingAnnotationDefinition::Note {
        characteristic,
        material_removal,
        ..
    } = &mut ok_default
    {
        *characteristic = Some("enum(?)".into());
        *material_removal = Some("any".into());
    }
    assert!(ok_default.validate().is_ok());

    let cl = DrawingAnnotationDefinition::Centerlines {
        name: "CL1".into(),
        view_name: "V1".into(),
        characteristic: None,
        material_removal: None,
    };
    assert_eq!(cl.name(), "CL1");
    assert!(cl.validate().is_ok());
    let bad_cl = DrawingAnnotationDefinition::Centerlines {
        name: "CL2".into(),
        view_name: "".into(),
        characteristic: None,
        material_removal: None,
    };
    assert!(bad_cl.validate().is_err());

    let mut dim = DrawingDimensionDefinition::new(
        "D1",
        "V1",
        DrawingDimensionKind::LinearHorizontal,
        [0.0, 0.0],
        [10.0, 0.0],
        [5.0, 5.0],
        10.0,
    );
    let dim_ann = DrawingAnnotationDefinition::Dimension(Box::new(dim.clone()));
    assert_eq!(dim_ann.name(), "D1");
    assert!(dim_ann.validate().is_ok());
    dim.model_value_mm = -1.0;
    assert!(
        DrawingAnnotationDefinition::Dimension(Box::new(dim))
            .validate()
            .is_err()
    );

    let origin = DrawingAnnotationDefinition::OrdinateOrigin(Box::new(DrawingOrdinateOrigin::new(
        "O1",
        "V1",
        [10.0, 10.0],
    )));
    assert_eq!(origin.name(), "O1");
    assert!(origin.validate().is_ok());

    let mut odim = DrawingOrdinateDimension::new(
        "OD1",
        "V1",
        "O1",
        DrawingOrdinateAxis::Horizontal,
        [20.0, 10.0],
        [20.0, 25.0],
        10.0,
    );
    let odim_ann = DrawingAnnotationDefinition::OrdinateDimension(Box::new(odim.clone()));
    assert_eq!(odim_ann.name(), "OD1");
    assert!(odim_ann.validate().is_ok());
    odim.model_value_mm = f64::NAN;
    assert!(
        DrawingAnnotationDefinition::OrdinateDimension(Box::new(odim))
            .validate()
            .is_err()
    );

    let lt = DrawingAnnotationDefinition::LeaderText(Box::new(DrawingLeaderTextDefinition::new(
        "L1",
        None,
        vec![[0.0, 0.0], [10.0, 10.0]],
        "Tap",
    )));
    assert_eq!(lt.name(), "L1");
    assert!(lt.validate().is_ok());

    let gt = DrawingAnnotationDefinition::GeneralTable(Box::new(
        DrawingGeneralTableDefinition::empty("GT1", [0.0, 0.0], 1, 0),
    ));
    assert_eq!((gt.name(), gt.requires_model()), ("GT1", false));
}

#[test]
fn text_note_style_runs_tokens_validation_and_document_crud() {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    doc.set_sheet_revision(0, "C").unwrap();
    let view = DrawingBaseViewDefinition::new("V1", BASE_VIEW_FRONT, 0.5, [100.0, 100.0]).unwrap();
    doc.add_base_view_definition(0, view).unwrap();

    let tmpl = "<Sheet Number>|<Sheet Name>|<Sheet Revision>|<Sheet Size>|<Initial View Scale>";
    let resolved = resolve_sheet_tokens(tmpl, &doc, 0);
    assert!(resolved.starts_with("1|Sheet:1|C|") && resolved.ends_with("|1:2"));
    assert_eq!(
        resolve_sheet_tokens("<Sheet Number>", &doc, 9),
        "<Sheet Number>"
    );

    let plain_a = DrawingTextStyleRun::plain("a");
    assert!(plain_a.same_style(&DrawingTextStyleRun::plain("b")));
    assert!(sync_runs_with_text(&[plain_a], "").is_empty());
    assert_eq!(
        sync_runs_with_text(&[], "abc"),
        vec![DrawingTextStyleRun::plain("abc")]
    );

    let bolded = apply_style_to_char_range("Hello World", &[], 0, 5, true, false, true);
    assert_eq!(bolded.len(), 2);
    assert!(bolded[0].bold && bolded[0].underline && !bolded[0].italic);
    assert_eq!(sync_runs_with_text(&bolded, "Hello World"), bolded);
    let edited = sync_runs_with_text(&bolded, "Hello CAD");
    assert_eq!((edited[0].text.as_str(), edited[0].bold), ("Hello", true));
    assert_eq!((edited[1].text.as_str(), edited[1].bold), (" CAD", false));

    let unbolded = apply_style_to_char_range("Hello World", &bolded, 5, 0, true, false, false);
    assert!(!unbolded[0].bold && unbolded[0].underline);
    assert_eq!(
        apply_style_to_char_range("Hello World", &bolded, 3, 3, true, true, true),
        bolded
    );

    let mut note = DrawingTextNoteDefinition::new("T1", [10.0, 20.0], "Rev <Sheet Revision>");
    assert_eq!(note.resolved_runs(&doc, 0)[0].text, "Rev C");
    note.runs = apply_style_to_char_range(&note.text, &[], 0, 3, true, false, false);
    let runs = note.resolved_runs(&doc, 0);
    assert_eq!((runs.len(), runs[1].text.as_str()), (2, " C"));

    let mut bad_box = note.clone();
    bad_box.box_corner_mm = Some([f64::NAN, 0.0]);
    assert!(bad_box.validate().is_err());
    let mut bad_pos = note.clone();
    bad_pos.position_mm = [f64::INFINITY, 0.0];
    assert!(bad_pos.validate().is_err());

    assert_eq!(doc.add_text_note(0, note.clone()).unwrap(), "T1");
    note.text = "Updated".into();
    doc.update_text_note(0, note).unwrap();
    assert_eq!(doc.text_notes_on_sheet(0)[0].text, "Updated");
    assert!(doc.text_notes_on_sheet(9).is_empty());

    let missing = DrawingTextNoteDefinition::new("NOPE", [0.0, 0.0], "x");
    assert!(doc.update_text_note(0, missing).is_err());
    let auto1 = doc
        .add_text_note(0, DrawingTextNoteDefinition::new("", [1.0, 1.0], "a"))
        .unwrap();
    let auto2 = doc
        .add_text_note(0, DrawingTextNoteDefinition::new(" ", [2.0, 2.0], "b"))
        .unwrap();
    assert_eq!((auto1.as_str(), auto2.as_str()), ("TEXT:1", "TEXT:2"));
    assert!(doc.delete_text_note(0, "TEXT:1").unwrap());
    assert!(!doc.delete_text_note(0, "TEXT:1").unwrap());
}
