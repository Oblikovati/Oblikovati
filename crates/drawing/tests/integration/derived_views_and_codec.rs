// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests covering B4 (`DrawingCodec` DocumentId + preserved streams/fields and
//! `DrawingDocument` dirty tracking) and B5 (derived view & centerline wire endpoints).

use crate::d3_hlr_projection::build_complex_d3_part;
use oblikovati_api::wire::{
    AddBaseViewArgs, AddCenterlinesArgs, AddDetailViewArgs, AddProjectedViewArgs,
    AddSectionViewArgs, AnnotationResult, ListDrawingAnnotationsResult, ListDrawingViewsResult,
    METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES, METHOD_DRAWING_ANNOTATIONS_LIST,
    METHOD_DRAWING_SET_MODEL_REFERENCE, METHOD_DRAWING_VIEWS_ADD_BASE,
    METHOD_DRAWING_VIEWS_ADD_DETAIL, METHOD_DRAWING_VIEWS_ADD_PROJECTED,
    METHOD_DRAWING_VIEWS_ADD_SECTION, METHOD_DRAWING_VIEWS_LIST, SetModelReferenceArgs, ViewResult,
};
use oblikovati_drawing::{
    DrawingBaseViewDefinition, DrawingCodec, DrawingCommandSlice, DrawingDocument,
};
use oblikovati_foundation::{Document, DocumentId};

#[test]
fn drawing_codec_preserves_document_id_extra_streams_and_dirty_transitions() {
    let id = DocumentId::new(888).unwrap();
    let mut doc = DrawingDocument::with_id(id, "DirtyAndCodecTest");
    assert_eq!(doc.base().id(), id);
    assert!(!doc.base().is_dirty());

    doc.set_model_reference("part.opd").unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    doc.set_drafting_standard("ansi").unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    let _ = doc.add_sheet_like_active().unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    doc.set_active_sheet(0).unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    doc.set_title_block(0, "bottomRight").unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    doc.set_sheet_revision(0, "C").unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    doc.set_zoned_border(0, [4, 3], ["numeric", "alphabetical"])
        .unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    let view = DrawingBaseViewDefinition::new(
        "Front",
        oblikovati_api::types::BASE_VIEW_FRONT,
        1.0,
        [150.0, 150.0],
    )
    .unwrap();
    doc.add_base_view_definition(0, view).unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    doc.rotate_view(0, "Front", 90.0).unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    let _ = doc
        .add_note("N1", [20.0, 20.0], "NOTE", [0.0, 0.0])
        .unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    doc.remove_annotation(0, "N1").unwrap();
    assert!(doc.base().is_dirty());
    doc.base_mut().mark_clean();

    // Preserve extra non-recipe model fields and streams across decode -> edit -> encode.
    let mut pkg = DrawingCodec::encode(&doc, None).unwrap();
    pkg = pkg.with_stream("custom/vendor-meta-v1", b"preserved-payload");
    let mut model = pkg
        .root()
        .get("model")
        .and_then(serde_yaml_ng::Value::as_mapping)
        .cloned()
        .unwrap();
    model.insert("customVendorFlag".into(), serde_yaml_ng::Value::Bool(true));
    pkg.root_mut()
        .insert("model".into(), serde_yaml_ng::Value::Mapping(model));

    let mut decoded = DrawingCodec::decode(id, &pkg).unwrap();
    assert_eq!(decoded.base().id(), id);
    assert!(!decoded.base().is_dirty());
    decoded.set_sheet_revision(0, "D").unwrap();
    assert!(decoded.base().is_dirty());

    let re_encoded = DrawingCodec::encode(&decoded, None).unwrap();
    assert_eq!(
        re_encoded
            .streams()
            .get("custom/vendor-meta-v1")
            .map(Vec::as_slice),
        Some(b"preserved-payload".as_slice())
    );
    let re_model = re_encoded
        .root()
        .get("model")
        .and_then(serde_yaml_ng::Value::as_mapping)
        .unwrap();
    assert_eq!(
        re_model.get("customVendorFlag"),
        Some(&serde_yaml_ng::Value::Bool(true))
    );
}

#[test]
fn drawing_wire_dispatches_derived_views_and_centerlines() {
    let evaluated = build_complex_d3_part();
    let mut doc = DrawingDocument::with_id(DocumentId::new(889).unwrap(), "DerivedWire");

    let ref_req = serde_json::to_string(&SetModelReferenceArgs {
        full_document_name: "complex.opd".into(),
    })
    .unwrap();
    let _ = DrawingCommandSlice::dispatch_wire(
        &mut doc,
        Some(&evaluated),
        METHOD_DRAWING_SET_MODEL_REFERENCE,
        &ref_req,
    )
    .unwrap();

    let base_req = serde_json::to_string(&AddBaseViewArgs {
        name: "Front".into(),
        orientation: "front".into(),
        scale: 1.0,
        style: "hiddenLine".into(),
        center_xmm: 120.0,
        center_ymm: 140.0,
    })
    .unwrap();
    let _: ViewResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_ADD_BASE,
            &base_req,
        )
        .unwrap(),
    )
    .unwrap();

    // 1. Projected view
    let proj_req = serde_json::to_string(&AddProjectedViewArgs {
        name: "Right".into(),
        base_view: "Front".into(),
        direction: "right".into(),
        center_xmm: 240.0,
        center_ymm: 140.0,
    })
    .unwrap();
    let proj: ViewResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_ADD_PROJECTED,
            &proj_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(proj.view.name, "Right");
    assert!(proj.view.visible_count > 0);

    // 2. Section view
    let sec_req = serde_json::to_string(&AddSectionViewArgs {
        name: "SectionA".into(),
        parent_view: "Front".into(),
        x1: 120.0,
        y1: 100.0,
        x2: 120.0,
        y2: 180.0,
        center_xmm: 330.0,
        center_ymm: 140.0,
        full_depth: true,
        section_depth_mm: 0.0,
        reverse: false,
        section_type: "none".into(),
        ..Default::default()
    })
    .unwrap();
    let sec: ViewResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_ADD_SECTION,
            &sec_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(sec.view.name, "SectionA");

    // 3. Detail view
    let det_req = serde_json::to_string(&AddDetailViewArgs {
        name: "DetailB".into(),
        parent_view: "Front".into(),
        boundary_xmm: 120.0,
        boundary_ymm: 140.0,
        radius_mm: 15.0,
        center_xmm: 120.0,
        center_ymm: 240.0,
        scale: 2.0,
    })
    .unwrap();
    let det: ViewResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_ADD_DETAIL,
            &det_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(det.view.name, "DetailB");
    assert!((det.view.scale - 2.0).abs() < 1.0e-9);

    let listed: ListDrawingViewsResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_LIST,
            "{}",
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(listed.views.unwrap().len(), 4);

    // 4. Centerlines wire endpoint
    let cl_req = serde_json::to_string(&AddCenterlinesArgs {
        name: "CL:1".into(),
        view_name: "Front".into(),
    })
    .unwrap();
    let cl: AnnotationResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut doc,
            Some(&evaluated),
            METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
            &cl_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(cl.annotation.kind, "centerline");
    assert_eq!(cl.annotation.view_name, "Front");
    assert!(cl.annotation.curve_count > 0);

    let anns: ListDrawingAnnotationsResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut doc,
            Some(&evaluated),
            METHOD_DRAWING_ANNOTATIONS_LIST,
            "{}",
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(anns.annotations.unwrap().len(), 1);
}
