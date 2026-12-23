// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral tests for sheets, formats, sheet sketches, views, validation, spelling,
//! arrowheads, and dimension ops.
use super::{
    DrawingAnnotationDefinition as Ann, DrawingBaseViewDefinition as View,
    DrawingBaseViewEdit as ViewEdit, DrawingDimensionDefinition as Dim, DrawingDocument as Doc,
    DrawingSheetFormat as Fmt, DrawingSheetRecipe as Sheet, DrawingSheetSketchEntity as Ent,
    DrawingViewLabelEdit as LblEdit, ProjectedDirection as Dir, spelling as sp, *,
};
use oblikovati_api::types::*;
use serde_json::json;
use std::collections::BTreeSet;

fn ln(start: [f64; 2], end: [f64; 2]) -> Ent {
    Ent::Line { start, end }
}
fn circ(center: [f64; 2], radius_mm: f64) -> Ent {
    Ent::Circle { center, radius_mm }
}
fn rect(corner_a: [f64; 2], corner_b: [f64; 2]) -> Ent {
    Ent::Rectangle { corner_a, corner_b }
}
fn hatch(x: f64, w: f64, h: f64, pat: &str, sc: f64) -> Ent {
    Ent::HatchRegion {
        x_mm: x,
        y_mm: 0.,
        width_mm: w,
        height_mm: h,
        pattern: pat.into(),
        scale_mm: sc,
    }
}
fn mk_detail() -> View {
    let v = json!({"identifier":"A","fenceCenterMm":[5.,-5.],"fenceExtentsMm":[12.,12.],"fullBoundary":true,"scaleFromBase":true});
    let s = serde_json::from_value(v).unwrap();
    let (f, st) = (BASE_VIEW_FRONT, FROM_BASE_VIEW_STYLE);
    View::new_detail("Det1", "Base1", f, 2., st, [250., 100.], s, None).unwrap()
}
fn mk_section() -> View {
    let v = json!({"identifier":"B","sketchName":"SecSk","linePointsMm":[[0.,-20.],[0.,20.]]});
    let s = serde_json::from_value(v).unwrap();
    let (f, st) = (BASE_VIEW_FRONT, FROM_BASE_VIEW_STYLE);
    View::new_section("Sec1", "Base1", f, 1., st, [300., 100.], s, None).unwrap()
}

#[test]
fn sheet_sketch_entities_validation_and_crud() {
    let l = ln([0., 0.], [20., 10.]);
    let c = circ([10., 10.], 5.);
    let r = rect([0., 0.], [30., 15.]);
    let hg = hatch(5., 20., 10., "general", 0.);
    let hc = hatch(5., 20., 10., "cross", 5.);
    let ha = hatch(0., 10., 10., "ansi31", 2.5);
    assert!(l.curve_count() == 1 && c.curve_count() == 16 && r.curve_count() == 4);
    assert!(hg.curve_count() == 6 && hc.curve_count() == 12 && ha.curve_count() == 8);

    let mk_sk = |n: &str, entities| DrawingSheetSketch {
        name: n.into(),
        entities,
    };
    let sk = mk_sk("S1", vec![l.clone(), c.clone(), r, hg]);
    assert!(sk.entity_count() == 4 && sk.curve_count() == 27 && sk.validate().is_ok());
    assert!(mk_sk(" ", vec![]).validate().is_err());

    let bad = [
        ln([f64::NAN, 0.], [1., 1.]),
        ln([0., 0.], [1., f64::INFINITY]),
        circ([f64::NAN, 0.], 5.),
        circ([0., 0.], 0.),
        rect([f64::INFINITY, 0.], [1., 1.]),
        hatch(f64::NAN, 10., 10., "general", 1.),
        hatch(0., 0., 10., "general", 1.),
        hatch(0., 10., 10., "general", -1.),
        hatch(0., 10., 10., "brick", 1.),
    ];
    assert!(bad.iter().all(|e| e.validate().is_err()));

    let mut doc = Doc::new();
    let s1 = doc.add_sheet_sketch(0, "").unwrap();
    assert!(s1.name == "SKETCH:1" && doc.add_sheet_sketch(0, "SKETCH:1").is_err());
    assert!(doc.add_sheet_sketch(9, "X").is_err());
    let s3 = doc.add_sheet_sketch(0, "SKETCH:3").unwrap();
    assert!(s3.name == "SKETCH:3" && doc.add_sheet_sketch(0, "").unwrap().name == "SKETCH:4");
    let u1 = doc.add_sheet_sketch_entity(0, "SKETCH:1", l).unwrap();
    assert_eq!(u1.entity_count(), 1);
    assert!(doc.add_sheet_sketch_entity(0, "MISSING", c).is_err());
    let h1 = doc.add_sheet_sketch_hatch(0, "", hc).unwrap();
    let h2 = doc.add_sheet_sketch_hatch(0, "SKETCH:1", ha).unwrap();
    assert!(h1.name == "SKETCH:5" && h2.entity_count() == 2);
    let mut dup = doc.recipe().clone();
    dup.sheets[0].sketches.push(s1);
    assert!(Doc::from_recipe(dup).is_err());
}

#[test]
fn sheet_formats_paper_sizes_borders_and_ops() {
    let a4 = Sheet::with_paper("A4Grid", "a4", "portrait", [0.; 2]).unwrap();
    let zoned = Fmt::new(a4.clone(), [4, 3], ["numeric", ""], "topLeft").unwrap();
    let plain = Fmt::new(a4.clone(), [0, 0], ["alphabetical", "none"], "").unwrap();
    assert_eq!(zoned.name(), "A4Grid");
    assert!(Fmt::new(a4.clone(), [-1, 0], ["", ""], "topLeft").is_err());
    assert!(Fmt::new(a4.clone(), [0, 0], ["bad", ""], "topLeft").is_err());
    assert!(Fmt::new(a4, [2, 2], ["", ""], "middle").is_err());

    let mut dirty = Sheet::a3_landscape("BadFmt");
    dirty.revision = "A".into();
    assert!(Fmt::from_blank_sheet(dirty).is_err());

    let mut doc = Doc::new();
    doc.define_sheet_format(zoned).unwrap();
    doc.define_sheet_format(plain).unwrap();
    assert_eq!(doc.recipe().sheet_formats.len(), 1);
    doc.add_sheet_using_format("Plate:1", "A4Grid").unwrap();
    assert!(doc.add_sheet_using_format("Plate:2", "Missing").is_err());
    doc.create_sheet_format_from_sheet(0, "FromA3").unwrap();
    assert!(doc.create_sheet_format_from_sheet(0, " ").is_err());
    assert!(doc.create_sheet_format_from_sheet(9, "Oob").is_err());
    let sizes = [
        ("a0", "A0", [841., 1189.]),
        ("a1", "A1", [594., 841.]),
        ("a2", "A2", [420., 594.]),
        ("a3", "A3", [297., 420.]),
        ("a4", "A4", [210., 297.]),
        ("ansiA", "A", [215.9, 279.4]),
        ("ansiB", "B", [279.4, 431.8]),
        ("ansiC", "C", [431.8, 558.8]),
        ("ansiD", "D", [558.8, 863.6]),
        ("ansiE", "E", [863.6, 1117.6]),
    ];
    for (w, l, [pw, ph]) in sizes {
        let p = Sheet::with_paper("P", w, "", [0.; 2]).unwrap();
        let ls = Sheet::with_paper("L", w, "landscape", [0.; 2]).unwrap();
        assert!(p.display_size_label() == l && p.dimensions_mm().unwrap() == [pw, ph]);
        assert_eq!(ls.dimensions_mm().unwrap(), [ph, pw]);
    }
    let mut custom = Sheet::with_paper("C:1", "", "portrait", [300., 200.]).unwrap();
    assert!(custom.display_size_label() == "Custom Size (mm)" && custom.base_name() == "C");
    custom.size_preset = "Arch D".into();
    assert_eq!(custom.display_size_label(), "Arch D");
    assert_eq!(Sheet::a3_landscape("Sheet:A").base_name(), "Sheet:A");
    assert!(Sheet::with_paper("B", "b5", "portrait", [0.; 2]).is_err());
    assert!(Sheet::with_paper("B", "a4", "skew", [0.; 2]).is_err());
    assert!(Sheet::with_paper("B", "custom", "portrait", [0., 100.]).is_err());

    let mut sh = Sheet::a3_landscape("Plain");
    assert_eq!(sh.border_margins_mm(), Some([20., 10., 10., 10.]));
    assert_eq!(sh.title_block_fields().unwrap().unwrap().len(), 6);
    (sh.border, sh.title_block) = (false, String::new());
    assert!(sh.border_margins_mm().is_none() && sh.title_block_fields().unwrap().is_none());
    assert_eq!(sh.paper_spelling().unwrap(), ["a3", "landscape", ""]);
    sh.title_block = "Custom".into();
    assert!(sh.title_block_fields().is_err());
    sh.size = SheetSize(999);
    assert!(sh.paper_spelling().is_err() && sh.dimensions_mm().is_err());
    sh.orientation = SheetOrientation(999);
    assert!(sh.dimensions_mm().is_err());
    (sh.orientation, sh.width_mm) = (SHEET_LANDSCAPE, -1.);
    assert!(sh.dimensions_mm().is_err());

    let zones = [
        (0, NUMERIC_BORDER_LABEL, "1"),
        (0, ALPHABETICAL_BORDER_LABEL, "A"),
        (25, ALPHABETICAL_BORDER_LABEL, "Z"),
        (26, ALPHABETICAL_BORDER_LABEL, "AA"),
        (701, ALPHABETICAL_BORDER_LABEL, "ZZ"),
        (0, NO_BORDER_LABEL, ""),
        (0, BorderLabelMode(99), ""),
    ];
    for (i, m, exp) in zones {
        assert_eq!(border_zone_label(i, m), exp);
    }
    assert!(doc.set_zoned_border(0, [0, 3], ["numeric", ""]).is_err());
    assert!(doc.set_zoned_border(0, [3, 3], ["bogus", ""]).is_err());
    doc.set_zoned_border(0, [4, 2], ["numeric", "alphabetical"])
        .unwrap();

    assert_eq!(doc.sheet_browser_label(99), "");
    let src = doc.sheets()[0].clone();
    let c1 = doc.paste_sheet_copy(&src).unwrap();
    let c2 = doc.paste_sheet_copy(&src).unwrap();
    assert_eq!(doc.sheets()[c1].name, "Copy of Sheet");
    assert_eq!(doc.sheets()[c2].name, "Copy of Sheet (2)");
    assert_eq!(doc.sheet_browser_label(c1), "Copy of Sheet");
    doc.set_active_sheet(doc.sheets().len() - 1).unwrap();
    assert!(!doc.activate_next_sheet());
    let dup = DrawingSheetEdit {
        name: "Sheet:1".into(),
        size: SHEET_SIZE_A3,
        size_preset: String::new(),
        orientation: SHEET_LANDSCAPE,
        width_mm: 0.,
        height_mm: 0.,
        revision: "R1".into(),
        title_block_at: BOTTOM_RIGHT_TITLE_BLOCK,
        exclude_from_count: false,
        exclude_from_printing: false,
    };
    assert!(doc.edit_sheet(99, dup.clone()).is_err() && doc.edit_sheet(1, dup).is_err());
}

#[test]
fn projected_directions_and_view_api_ops() {
    assert!(Dir::parse("above") == Some(Dir::Above) && Dir::parse("below") == Some(Dir::Below));
    // The API contract of `drawingViews.addProjected` names the directions right/left/up/down.
    assert!(Dir::parse("up") == Some(Dir::Above) && Dir::parse("down") == Some(Dir::Below));
    assert!(Dir::parse("left") == Some(Dir::Left) && Dir::parse("right") == Some(Dir::Right));
    assert!(
        Dir::parse("iso") == Some(Dir::Diagonal) && Dir::parse("diagonal") == Some(Dir::Diagonal)
    );
    assert_eq!(Dir::parse("sideways"), None);
    assert!(Dir::from_offset([0., 0.], [0., 50.]) == Dir::Above);
    assert!(Dir::from_offset([0., 0.], [0., -50.]) == Dir::Below);
    assert!(Dir::from_offset([0., 0.], [-50., 0.]) == Dir::Left);
    assert!(Dir::from_offset([0., 0.], [50., 0.]) == Dir::Right);
    assert!(Dir::from_offset([0., 0.], [40., 40.]) == Dir::Diagonal);
    let bases = [
        BASE_VIEW_FRONT,
        BASE_VIEW_BACK,
        BASE_VIEW_TOP,
        BASE_VIEW_BOTTOM,
        BASE_VIEW_RIGHT,
        BASE_VIEW_LEFT,
        BASE_VIEW_ISO,
    ];
    for b in bases {
        for d in [Dir::Above, Dir::Below, Dir::Left, Dir::Right, Dir::Diagonal] {
            let a = projected_orientation(b, d, DRAFTING_ANSI);
            let i = projected_orientation(b, d, DRAFTING_ISO);
            let ok = if d == Dir::Diagonal || b == BASE_VIEW_ISO {
                a == BASE_VIEW_ISO && i == BASE_VIEW_ISO
            } else {
                a != b && i != b
            };
            assert!(ok);
        }
    }
    assert!(projected_orientation(BASE_VIEW_FRONT, Dir::Above, DRAFTING_ANSI) == BASE_VIEW_TOP);
    assert!(projected_orientation(BASE_VIEW_FRONT, Dir::Above, DRAFTING_ISO) == BASE_VIEW_BOTTOM);

    let mut doc = Doc::new();
    let mut draft = View::new("Draft1", BASE_VIEW_FRONT, 1., [50., 50.]).unwrap();
    draft.kind = DRAWING_VIEW_DRAFT;
    doc.add_view_definition(0, draft).unwrap();

    let front = View::new("Front", BASE_VIEW_FRONT, 1., [100., 120.]).unwrap();
    assert!(doc.add_view_definition(0, front.clone()).is_err());
    doc.set_model_reference("part.opd").unwrap();
    doc.add_view_definition(0, front.clone()).unwrap();
    assert!(doc.add_view_definition(0, front).is_err());
    let side = View::new("Side", BASE_VIEW_RIGHT, 1., [220., 180.]).unwrap();
    doc.add_view_definition(0, side).unwrap();

    let r = doc.set_view_display_tangent_edges(0, "Front", false);
    assert!(r.is_ok() && !doc.sheets()[0].views[1].display_tangent_edges);
    assert!(doc.set_view_display_tangent_edges(0, "X", true).is_err());

    let ok1 = doc.align_view(0, "Side", "Front", "horizontal", Some("center"));
    let s = &doc.sheets()[0].views[2];
    assert!(ok1.is_ok() && s.center_y_mm == 120. && s.justification.as_deref() == Some("center"));
    let r = doc.align_view(0, "Side", "Front", "vertical", None);
    assert!(r.is_ok() && doc.sheets()[0].views[2].center_x_mm == 100.);
    let r = doc.align_view(0, "Side", "Front", "inPosition", None);
    assert!(r.is_ok());
    let r = doc.align_view(0, "Side", "Side", "horizontal", None);
    assert!(r.is_err());
    let r = doc.align_view(0, "Side", "Front", "diagonal", None);
    assert!(r.is_err());
    doc.align_view(0, "Side", "", "", Some("fixed")).unwrap();
    let s = &doc.sheets()[0].views[2];
    assert!(s.alignment_broken && s.aligned_to.is_none());
}

#[test]
fn view_definitions_labels_edits_and_validation() {
    for (s, exp) in [
        (0., "1:1"),
        (f64::NAN, "1:1"),
        (2., "2:1"),
        (2.5, "2.5:1"),
        (0.01, "1:100"),
        (0.3, "1:3.3333"),
    ] {
        assert_eq!(format_scale(s), exp);
    }
    let mut doc = Doc::default();
    doc.set_model_reference("asm.opd").unwrap();
    assert_eq!(doc.named_or_active_sheet("").unwrap(), 0);
    assert_eq!(doc.named_or_active_sheet("Sheet:1").unwrap(), 0);
    assert!(doc.sheet_index("Nope").is_err() && doc.set_drafting_standard("din").is_err());
    doc.set_drafting_standard("ansi").unwrap();
    assert_eq!(doc.standard_style().wire_name, "ansi");
    doc.set_title_block(0, "topRight").unwrap();
    doc.set_sheet_revision(0, "B").unwrap();
    assert!(doc.set_sheet_revision(0, "B\0").is_err());
    assert!(doc.set_active_sheet(5).is_err() && doc.remove_sheet("Sheet:1").is_err());

    let mut base = View::new("Base1", BASE_VIEW_FRONT, 1., [100., 100.]).unwrap();
    (base.model_reference, base.style) = (Some("bracket.opd".into()), WIREFRAME_VIEW_STYLE);
    let proj = View::new_projected("Proj1", "Base1", BASE_VIEW_TOP, 1., [100., 180.]).unwrap();
    let fr = auxiliary_frame_from_parent_edge(BASE_VIEW_FRONT, [1., 1.], 1.).unwrap();
    let aux = View::new_auxiliary("Aux1", "Base1", BASE_VIEW_FRONT, fr, 1., [200., 180.]).unwrap();
    let (det, sec) = (mk_detail(), mk_section());
    assert!(det.display_identifier() == "A" && sec.display_identifier() == "B");
    assert!(proj.label().is_empty() && proj.scale_from_base());
    assert!(det.scale_from_base() && sec.scale_from_base());
    assert!(det.label() == "DETAIL A  SCALE 2:1" && sec.label() == "SECTION B-B  SCALE 1:1");

    for v in [base.clone(), proj, aux, det, sec] {
        doc.add_base_view_definition(0, v).unwrap();
    }
    assert!(doc.add_base_view_definition(0, base).is_err());
    let vs = &doc.sheets()[0].views;
    assert_eq!(vs[1].resolved_model_reference(vs, "fb.opd"), "bracket.opd");
    assert_eq!(vs[1].resolved_style(vs), WIREFRAME_VIEW_STYLE);

    for (sn, ss, exp) in [
        (false, true, "SCALE 1:1"),
        (true, false, "Base1"),
        (false, false, ""),
    ] {
        let mut ed = LblEdit::default();
        (ed.show_name, ed.show_scale, ed.position_mm) = (Some(sn), Some(ss), Some([10., 20.]));
        doc.set_view_label(0, "Base1", ed).unwrap();
        assert_eq!(doc.sheets()[0].views[0].label(), exp);
    }
    assert_eq!(doc.sheets()[0].views[0].label_position_mm(), [10., 20.]);
    let bad_lbl = LblEdit {
        text: Some("bad\0"),
        ..Default::default()
    };
    assert!(doc.set_view_label(0, "Base1", bad_lbl).is_err());

    let mut ve = ViewEdit::default();
    (ve.name, ve.orientation, ve.scale) = (Some("Main"), Some(BASE_VIEW_RIGHT), Some(0.5));
    (ve.style, ve.show_label, ve.label_text) =
        (Some(SHADED_VIEW_STYLE), Some(true), Some("CUSTOM"));
    doc.edit_base_view(0, "Base1", ve).unwrap();
    let vs = &doc.sheets()[0].views;
    assert!(vs[0].label() == "CUSTOM" && vs[1].parent_view.as_deref() == Some("Main"));
    assert!(vs[1].scale == 0.5 && vs[3].orientation == BASE_VIEW_RIGHT);
    let dup_v = ViewEdit {
        name: Some("Proj1"),
        ..Default::default()
    };
    assert!(doc.edit_base_view(0, "Main", dup_v).is_err());
    let mut dv = ViewEdit::default();
    (dv.name, dv.scale_from_base) = (Some("Z"), Some(true));
    doc.edit_base_view(0, "Det1", dv).unwrap();
    let d3 = &doc.sheets()[0].views[3];
    assert!(d3.display_identifier() == "Z" && d3.scale == 0.5);

    let mut dp = DrawingDetailPropertiesEdit {
        fence_shape: Some(DetailFenceShape::Rectangular),
        cutout_shape: Some(DetailCutoutShape::Irregular),
        ..Default::default()
    };
    (dp.attach_fence, dp.full_boundary, dp.connection_line) = (Some(true), Some(true), Some(true));
    doc.edit_detail_properties(0, "Det1", dp).unwrap();
    let mut sec_p = DrawingSectionPropertiesEdit::default();
    (sec_p.depth_mode, sec_p.depth_distance_mm) = (Some(SectionDepthMode::Distance), Some(15.));
    doc.edit_section_properties(0, "Sec1", sec_p).unwrap();
    let e1 = doc.edit_detail_properties(0, "Main", Default::default());
    let e2 = doc.edit_section_properties(0, "Main", Default::default());
    assert!(e1.is_err() && e2.is_err());

    let r1 = doc.set_projected_view_alignment(0, "Proj1", true, "", None);
    assert!(r1.is_ok() && doc.sheets()[0].views[1].label().starts_with("VIEW A-A"));
    let r2 = doc.set_projected_view_alignment(0, "Proj1", false, "vertical", None);
    assert!(r2.is_ok() && !doc.sheets()[0].views[1].alignment_broken);
    let r3 = doc.set_projected_view_alignment(0, "Main", true, "", None);
    assert!(r3.is_err());
    doc.rotate_view(0, "Main", 45.).unwrap();
    assert!(doc.rotate_view(0, "Main", f64::NAN).is_err());
    doc.remove_view(0, "Aux1").unwrap();

    assert!(View::new("Bad", BASE_VIEW_FRONT, -1., [0., 0.]).is_err());
    let mut bv = View::new("V", BASE_VIEW_FRONT, 1., [0., 0.]).unwrap();
    let bad_k = [
        DRAWING_VIEW_DETAIL,
        DRAWING_VIEW_SECTION,
        DrawingViewType(999),
    ];
    for k in bad_k {
        bv.kind = k;
        assert!(bv.validate().is_err());
    }
    (bv.kind, bv.rotation_deg) = (DRAWING_VIEW_BASE, f64::INFINITY);
    assert!(bv.validate().is_err());

    let r0 = doc.recipe().clone();
    let (mut r1, mut r2, mut r3, mut r4) = (r0.clone(), r0.clone(), r0.clone(), r0);
    r1.sheets.clear();
    r2.standard = DraftingStandard(999);
    r3.sheets.push(Sheet::a3_landscape("Sheet:1"));
    r4.sheets[0].title_block_at = TitleBlockLocation(999);
    for r in [r1, r2, r3, r4] {
        assert!(Doc::from_recipe(r).is_err());
    }
    let j = json!({"kind":"partsList","name":"PL1","xmm":10.,"ymm":10.});
    doc.add_annotation_definition(0, serde_json::from_value::<Ann>(j).unwrap())
        .unwrap();
    assert!(doc.set_model_reference("").is_err());
}

#[test]
fn spelling_arrowheads_and_dimension_ops() {
    assert!(sp::sheet_size::parse("a2") == Some(SHEET_SIZE_A2));
    assert!(sp::sheet_orientation::parse("portrait") == Some(SHEET_PORTRAIT));
    assert!(sp::base_orientation::parse("iso") == Some(BASE_VIEW_ISO));
    assert!(sp::view_style::parse("fromBase") == Some(FROM_BASE_VIEW_STYLE));
    assert!(sp::drafting_standard::parse("ISO") == Some(DRAFTING_ISO));
    assert!(sp::view_kind::parse("overlay") == Some(DRAWING_VIEW_OVERLAY));
    assert!(sp::title_block_location::parse("topLeft") == Some(TOP_LEFT_TITLE_BLOCK));
    assert!(sp::border_label::parse("numeric") == Some(NUMERIC_BORDER_LABEL));
    assert!(parse_material_removal("required").unwrap() == MATERIAL_REMOVAL_REQUIRED);
    assert!(parse_geometric_characteristic("flatness").unwrap() == CHARACTERISTIC_FLATNESS);
    assert!(parse_material_removal("x").is_err() && parse_geometric_characteristic("x").is_err());

    let labels: BTreeSet<_> = DrawingArrowheadStyle::ALL
        .iter()
        .map(|s| s.label())
        .collect();
    assert_eq!(labels.len(), 21);
    for st in DrawingArrowheadStyle::ALL {
        let j = serde_json::to_string(&st).unwrap();
        let back: DrawingArrowheadStyle = serde_json::from_str(&j).unwrap();
        assert_eq!(back, st);
    }

    let mut doc = Doc::new();
    assert!(doc.dimension_styles().len() == 1 && doc.dimensions_on_sheet(9).is_empty());
    assert_eq!(doc.resolve_dimension_style(None).name, "Default (ISO)");

    let kind = DrawingDimensionKind::LinearHorizontal;
    let mut dim = Dim::new("", "Front", kind, [0., 0.], [50., 0.], [25., -10.], 50.);
    dim.baseline_set_id = Some(doc.next_baseline_set_id(0));
    let assigned = doc.add_drawing_dimension(0, dim.clone()).unwrap();
    assert!(assigned == "Dim1" && doc.next_dimension_name(0) == "Dim2");
    assert_eq!(doc.next_baseline_set_id(0), "BaselineSet2");
    assert!(doc.add_drawing_dimension(9, dim.clone()).is_err());

    (dim.name, dim.model_value_mm) = (assigned, 60.);
    doc.update_drawing_dimensions(0, vec![dim.clone()]).unwrap();
    assert_eq!(doc.dimensions_on_sheet(0)[0].model_value_mm, 60.);
    dim.name = "Missing".into();
    assert!(doc.update_drawing_dimension(0, dim.clone()).is_err());
    assert!(doc.update_drawing_dimension(9, dim).is_err());
    assert!(doc.delete_drawing_dimension(0, "Dim1").unwrap());
    assert!(!doc.delete_drawing_dimension(0, "Dim1").unwrap());
    assert!(doc.delete_drawing_dimension(9, "Dim1").is_err());

    let mut st = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    (st.name, st.is_standard) = ("Shop".into(), false);
    st.linear_unit = DrawingLinearUnit::Centimeters;
    doc.save_dimension_style(st.clone()).unwrap();
    st.linear_precision = 3;
    doc.save_dimension_style(st.clone()).unwrap();
    assert_eq!(
        doc.resolve_dimension_style(Some("Shop")).linear_precision,
        3
    );
    st.name = " ".into();
    assert!(doc.save_dimension_style(st).is_err());

    let copied = doc.copy_dimension_style("Shop", "ShopCopy", false).unwrap();
    assert!(copied.name == "ShopCopy" && !copied.is_standard);
    for (src, dst) in [("Shop", " "), ("Shop", "ShopCopy"), ("Nope", "NewOne")] {
        assert!(doc.copy_dimension_style(src, dst, false).is_err());
    }
}
