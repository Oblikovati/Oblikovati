// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::{topexp, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCone;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use crate::feature::thread::{ThreadHandedness, ThreadSpecification};

#[test]
fn cone_face_detected_as_external_conical_and_rejects_jis_pipe_display() {
    let mut maker = BRepPrimAPIMakeCone::new(0.8331, 0.98, 4.904).unwrap();
    let shape = maker.shape().unwrap().clone();
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(&shape, ShapeEnum::Face, &mut faces).unwrap();
    let cone_face = (1..=faces.extent())
        .filter_map(|i| faces.find_key(i).ok().cloned())
        .find(is_threadable_surface)
        .expect("expected conical side face");
    let info = inspect_threadable_face(Some(&shape), &cone_face)
        .unwrap()
        .unwrap();
    assert!(info.conical && !info.internal);
    assert!((info.full_depth_cm - 4.906_199_7).abs() < 1e-3, "{info:?}");
    let ok_taper = ResolvedThread {
        body: Vec::new(),
        face: Vec::new(),
        full_depth: false,
        depth_cm: Some(1.0),
        offset_cm: 0.0,
        display_in_model: true,
        spec: ThreadSpecification {
            thread_type: "ISO Taper External".into(),
            size: "R 6".into(),
            designation: "R 6".into(),
            class: "6g".into(),
            handedness: ThreadHandedness::RightHand,
        },
    };
    assert!(validate_thread_compatibility(&info, &ok_taper).is_ok());
    assert!(
        !build_thread_overlay_triangles(&cone_face, &info, &ok_taper)
            .unwrap()
            .is_empty()
    );
    let bad_jis = ResolvedThread {
        spec: ThreadSpecification {
            thread_type: "JIS Pipe Threads".into(),
            size: "16.662".into(),
            designation: "G 3/8".into(),
            class: "B".into(),
            handedness: ThreadHandedness::RightHand,
        },
        ..ok_taper
    };
    assert!(validate_thread_compatibility(&info, &bad_jis).is_err());
    assert!(
        validate_thread_compatibility(
            &info,
            &ResolvedThread {
                display_in_model: false,
                ..bad_jis
            }
        )
        .is_ok()
    );
}
