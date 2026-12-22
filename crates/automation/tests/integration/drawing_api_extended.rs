// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests covering all 39 newly wired drawing API methods across
//! `drawingViews.*`, `drawingDimensions.*`, `drawingAnnotations.*`, and `drawingSketches.*`.
#[path = "drawing_api_extended/annotations_sketches.rs"]
mod annotations_sketches;
#[path = "drawing_api_extended/helpers.rs"]
mod helpers;

use helpers::drawing_workspace;
use oblikovati_api::{
    client::Client,
    json::EmptyObject,
    types::{
        DimensionTolerance, InspectionDimension, LIMITS_TOLERANCE, ROUNDED_ENDS_INSPECTION_BORDER,
        SYMMETRIC_TOLERANCE,
    },
    wire::{
        AddAngularDimensionArgs, AddArcLengthDimensionArgs, AddAuxiliaryViewArgs, AddBreakViewArgs,
        AddBreakoutViewArgs, AddDetailViewArgs, AddDimensionSetArgs, AddDraftViewArgs,
        AddLinearDimensionArgs, AddOrdinateDimensionsArgs, AddProjectedViewArgs,
        AddRadialDimensionArgs, AddSectionViewArgs, AddSliceViewArgs, AddViewCropArgs,
        AlignViewArgs, DeleteDimensionArgs, ListRetrievableDimensionsArgs, RemoveViewCropArgs,
        RetrieveDimensionsArgs, SetDimensionInspectionArgs, SetDimensionTextStyleArgs,
        SetDimensionToleranceArgs, SetViewDisplayArgs, ViewCurvesArgs,
    },
};
use oblikovati_automation::FileHost;

#[test]
fn extended_drawing_views_workflow_and_validation() {
    let (mut files, mut guids) = drawing_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let views = client.drawing_views();

    let proj = views
        .add_projected(&AddProjectedViewArgs {
            name: "RIGHT".into(),
            base_view: "FRONT".into(),
            direction: "right".into(),
            center_xmm: 240.0,
            center_ymm: 100.0,
        })
        .expect("addProjected");
    assert_eq!(
        (proj.view.type_.as_str(), proj.view.projected),
        ("projected", true)
    );
    assert_eq!(proj.view.direction, "right");

    let aux = views
        .add_auxiliary(&AddAuxiliaryViewArgs {
            name: "AUX".into(),
            parent_view: "FRONT".into(),
            fold_angle_deg: 30.0,
            center_xmm: 120.0,
            center_ymm: 220.0,
        })
        .expect("addAuxiliary");
    assert_eq!(aux.view.type_, "auxiliary");

    let sec = views
        .add_section(&AddSectionViewArgs {
            name: "SEC".into(),
            parent_view: "FRONT".into(),
            x1: 120.0,
            y1: 70.0,
            x2: 120.0,
            y2: 130.0,
            center_xmm: 320.0,
            center_ymm: 100.0,
            full_depth: false,
            section_depth_mm: 15.0,
            reverse: true,
            section_type: "half".into(),
        })
        .expect("addSection");
    assert_eq!(sec.view.type_, "section");
    assert!(sec.view.section_reverse && sec.view.section_type == "half");

    let det = views
        .add_detail(&AddDetailViewArgs {
            name: "DET".into(),
            parent_view: "FRONT".into(),
            boundary_xmm: 120.0,
            boundary_ymm: 100.0,
            radius_mm: 25.0,
            scale: 4.0,
            center_xmm: 360.0,
            center_ymm: 200.0,
        })
        .expect("addDetail");
    assert_eq!(det.view.type_, "detail");

    let brk = views
        .add_break(&AddBreakViewArgs {
            name: "BRK".into(),
            parent_view: "FRONT".into(),
            orientation: "horizontal".into(),
            gap_start_mm: 110.0,
            gap_end_mm: 130.0,
            center_xmm: 120.0,
            center_ymm: 300.0,
        })
        .expect("addBreak");
    assert_eq!(brk.view.type_, "break");

    let slice = views
        .add_slice(&AddSliceViewArgs {
            name: "SL".into(),
            parent_view: "FRONT".into(),
            x1: 80.0,
            y1: 100.0,
            x2: 160.0,
            y2: 100.0,
            center_xmm: 220.0,
            center_ymm: 240.0,
        })
        .expect("addSlice");
    assert_eq!(slice.view.type_, "slice");

    let bo = views
        .add_breakout(&AddBreakoutViewArgs {
            name: "BO".into(),
            parent_view: "FRONT".into(),
            boundary_xmm: 120.0,
            boundary_ymm: 100.0,
            radius_mm: 20.0,
            center_xmm: 300.0,
            center_ymm: 240.0,
        })
        .expect("addBreakout");
    assert_eq!(bo.view.type_, "breakout");

    let draft = views
        .add_draft(&AddDraftViewArgs {
            name: "DR".into(),
            width_mm: 80.0,
            height_mm: 50.0,
            center_xmm: 60.0,
            center_ymm: 240.0,
        })
        .expect("addDraft");
    assert_eq!(
        (draft.view.type_.as_str(), draft.view.visible_count),
        ("draft", 4)
    );

    let disp = views
        .set_display(&SetViewDisplayArgs {
            name: "FRONT".into(),
            display_tangent_edges: Some(Box::new(false)),
        })
        .expect("setDisplay");
    assert!(
        !disp
            .views
            .expect("views")
            .iter()
            .find(|v| v.name == "FRONT")
            .expect("FRONT")
            .display_tangent_edges
    );

    let aligned = views
        .align(&AlignViewArgs {
            name: "DR".into(),
            anchor_view: "FRONT".into(),
            alignment: "horizontal".into(),
            justification: "fixed".into(),
        })
        .expect("align");
    let dr = aligned
        .views
        .expect("views")
        .into_iter()
        .find(|v| v.name == "DR")
        .expect("DR");
    assert!(dr.aligned && dr.aligned_to == "FRONT" && dr.alignment == "horizontal");

    let cropped = views
        .add_crop(&AddViewCropArgs {
            view: "FRONT".into(),
            shape: "rectangle".into(),
            x0: 100.0,
            y0: 80.0,
            x1: 140.0,
            y1: 120.0,
            break_mark: "zigzag".into(),
            ..Default::default()
        })
        .expect("addCrop");
    assert_eq!(
        cropped
            .views
            .expect("views")
            .iter()
            .find(|v| v.name == "FRONT")
            .expect("FRONT")
            .crop_count,
        1
    );

    let uncropped = views
        .remove_crop(&RemoveViewCropArgs {
            view: "FRONT".into(),
        })
        .expect("removeCrop");
    assert_eq!(
        uncropped
            .views
            .expect("views")
            .iter()
            .find(|v| v.name == "FRONT")
            .expect("FRONT")
            .crop_count,
        0
    );

    let curves = views
        .curves(&ViewCurvesArgs { view: "DR".into() })
        .expect("draft curves");
    assert_eq!(curves.segments.as_ref().map_or(0, Vec::len), 4);
    assert!(
        views
            .curves(&ViewCurvesArgs {
                view: "NOPE".into()
            })
            .is_err()
    );
}

#[test]
fn extended_drawing_dimensions_workflow() {
    let (mut files, mut guids) = drawing_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let dims = client.drawing_dimensions();

    assert!(
        dims.list(&EmptyObject {})
            .expect("empty list")
            .dimensions
            .is_none()
    );

    let lin = dims.add_linear(&horizontal_l1_args()).expect("addLinear");
    assert_eq!(lin.dimension.type_, "horizontal");
    assert!((lin.dimension.value_mm - 20.0).abs() < 1e-6);

    let rad = dims
        .add_radial(&AddRadialDimensionArgs {
            name: "R1".into(),
            view_name: "FRONT".into(),
            type_: "diameter".into(),
            pick_xmm: 130.0,
            pick_ymm: 100.0,
        })
        .expect("addRadial");
    assert_eq!(rad.dimension.type_, "diameter");

    let ang = dims
        .add_angular(&AddAngularDimensionArgs {
            name: "A1".into(),
            view_name: "FRONT".into(),
            x1: 140.0,
            y1: 100.0,
            x2: 120.0,
            y2: 120.0,
        })
        .expect("addAngular");
    assert!((ang.dimension.value_deg - 90.0).abs() < 1e-4);

    let arc = dims
        .add_arc_length(&AddArcLengthDimensionArgs {
            name: "ARC1".into(),
            view_name: "FRONT".into(),
            pick_xmm: 130.0,
            pick_ymm: 100.0,
        })
        .expect("addArcLength");
    assert_eq!(arc.dimension.type_, "arcLength");

    let pts = Some(vec![
        Some(vec![100., 100.]),
        Some(vec![120., 100.]),
        Some(vec![150., 100.]),
    ]);
    assert_eq!(
        dims.add_baseline(&AddDimensionSetArgs {
            view_name: "FRONT".into(),
            type_: "horizontal".into(),
            points: pts.clone(),
        })
        .expect("addBaseline")
        .dimensions
        .as_ref()
        .map_or(0, Vec::len),
        2
    );
    assert_eq!(
        dims.add_chain(&AddDimensionSetArgs {
            view_name: "FRONT".into(),
            type_: "horizontal".into(),
            points: pts,
        })
        .expect("addChain")
        .dimensions
        .as_ref()
        .map_or(0, Vec::len),
        2
    );
    assert_eq!(
        dims.add_ordinate(&AddOrdinateDimensionsArgs {
            view_name: "FRONT".into(),
            axis: "horizontal".into(),
            datum: Some(vec![100.0, 100.0]),
            points: Some(vec![Some(vec![120.0, 100.0]), Some(vec![140.0, 100.0])]),
        })
        .expect("addOrdinate")
        .dimensions
        .as_ref()
        .map_or(0, Vec::len),
        2
    );

    let styled = dims
        .set_text_style(&SetDimensionTextStyleArgs {
            name: "L1".into(),
            prefix: Some(Box::new("TYP ".into())),
            suffix: Some(Box::new(" mm".into())),
            dual_unit: Some(Box::new(true)),
            ..Default::default()
        })
        .expect("setTextStyle");
    assert!(
        styled
            .dimensions
            .expect("dims")
            .iter()
            .find(|d| d.name == "L1")
            .expect("L1")
            .dual_unit
    );

    let toled = dims
        .set_tolerance(&SetDimensionToleranceArgs {
            name: "L1".into(),
            tolerance: DimensionTolerance {
                type_: SYMMETRIC_TOLERANCE,
                plus: 0.05,
                minus: 0.05,
                fit: String::new(),
                precision: 2,
            },
        })
        .expect("setTolerance");
    assert!(
        toled
            .dimensions
            .expect("dims")
            .iter()
            .find(|d| d.name == "L1")
            .expect("L1")
            .tolerance
            .is_some()
    );

    let insp = dims
        .set_inspection(&SetDimensionInspectionArgs {
            name: "L1".into(),
            inspection: InspectionDimension {
                shape: ROUNDED_ENDS_INSPECTION_BORDER,
                label: "CTQ".into(),
                rate: "100%".into(),
            },
        })
        .expect("setInspection");
    assert!(
        insp.dimensions
            .expect("dims")
            .iter()
            .find(|d| d.name == "L1")
            .expect("L1")
            .inspection
            .is_some()
    );

    assert_eq!(
        dims.list_retrievable(&ListRetrievableDimensionsArgs {
            view_name: "FRONT".into(),
        })
        .expect("listRetrievable")
        .dimensions
        .as_ref()
        .map_or(0, Vec::len),
        2
    );
    let ret = dims
        .retrieve(&RetrieveDimensionsArgs {
            view_name: "FRONT".into(),
            names: Some(vec!["d0".into()]),
            offset_mm: 15.0,
        })
        .expect("retrieve")
        .dimensions
        .expect("retrieved");
    assert_eq!(ret.len(), 1);
    assert!(ret[0].retrieved && ret[0].retrieved_from == "d0");

    let after = dims
        .delete(&DeleteDimensionArgs { name: "L1".into() })
        .expect("delete");
    assert!(
        !after
            .dimensions
            .expect("dims")
            .iter()
            .any(|d| d.name == "L1")
    );
}

fn horizontal_l1_args() -> AddLinearDimensionArgs {
    AddLinearDimensionArgs {
        name: "L1".into(),
        view_name: "FRONT".into(),
        type_: "horizontal".into(),
        x1: 100.0,
        y1: 100.0,
        x2: 140.0,
        y2: 100.0,
        offset_mm: 12.0,
    }
}

fn dim_text(result: oblikovati_api::wire::ListDrawingDimensionsResult, name: &str) -> String {
    let dims = result.dimensions.expect("dims");
    dims.into_iter().find(|d| d.name == name).expect(name).text
}

fn limits_tol_args(name: &str) -> SetDimensionToleranceArgs {
    let tolerance = DimensionTolerance {
        type_: LIMITS_TOLERANCE,
        plus: 0.05,
        minus: 0.02,
        precision: 2,
        ..Default::default()
    };
    SetDimensionToleranceArgs {
        name: name.into(),
        tolerance,
    }
}

#[test]
fn wire_dimension_text_formats_linear_limits_with_prefix_and_suffix() {
    let (mut files, mut guids) = drawing_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let dims = client.drawing_dimensions();
    dims.add_linear(&horizontal_l1_args()).expect("addLinear");
    let lim = dims
        .set_tolerance(&limits_tol_args("L1"))
        .expect("setLimits");
    assert_eq!(dim_text(lim, "L1"), "20.05 / 19.98");
    let style = SetDimensionTextStyleArgs {
        name: "L1".into(),
        prefix: Some(Box::new("TYP ".into())),
        suffix: Some(Box::new(" mm".into())),
        ..Default::default()
    };
    let styled = dims.set_text_style(&style).expect("setTextStyle");
    assert_eq!(dim_text(styled, "L1"), "TYP 20.05 / 19.98 mm");
}

#[test]
fn wire_dimension_text_formats_diameter_with_limits_stacked() {
    let (mut files, mut guids) = drawing_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let dims = client.drawing_dimensions();
    let add = AddRadialDimensionArgs {
        name: "D1".into(),
        view_name: "FRONT".into(),
        type_: "diameter".into(),
        pick_xmm: 130.0,
        pick_ymm: 100.0,
    };
    let dia = dims.add_radial(&add).expect("addDiameter");
    assert!(dia.dimension.text.starts_with('Ø'));
    let res = dims
        .set_tolerance(&limits_tol_args("D1"))
        .expect("setLimits");
    let d1 = dim_text(res, "D1");
    assert!(d1.starts_with('Ø') && d1.contains(" / "), "got {d1}");
}
