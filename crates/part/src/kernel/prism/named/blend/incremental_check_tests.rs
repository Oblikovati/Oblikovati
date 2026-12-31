// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
use martensite_tkmath::gp::Point3;
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

#[test]
fn incremental_per_face_volume_matches_full_analytic_properties() {
    let box_shape =
        BRepPrimAPIMakeBox::from_points(Point3::new(-2.0, -3.0, -1.0), Point3::new(4.0, 5.0, 7.0))
            .expect("box")
            .shape()
            .expect("box shape")
            .clone();
    let full_box =
        crate::kernel::checked_shape::analytic_properties(&box_shape, "full box").expect("full");
    let (inc_box, cache) =
        incremental_analytic_properties(&box_shape, None, "inc box").expect("inc");
    assert!((inc_box.volume - full_box.volume).abs() < 1e-6);
    for i in 0..3 {
        assert!((inc_box.centroid[i] - full_box.centroid[i]).abs() < 1e-6);
    }

    let cyl = BRepPrimAPIMakeCylinder::new(1.0, 10.0)
        .shape()
        .expect("cyl shape")
        .clone();
    let mut copier = crate::kernel::checked_shape::copy_shape(&box_shape, "copy").expect("copy");
    let remapped = cache.remap_through_copy(&mut copier);
    let copied_box = copier.shape().expect("copied").clone();
    let target_snapshot = TargetTopologySnapshot::capture(&copied_box, "copied").expect("snap");
    let cut = BRepAlgoAPICut::from_shapes(&copied_box, &cyl).expect("cut");
    let cut_shape = cut.shape().to_shape();

    let full_cut = crate::kernel::checked_shape::analytic_properties(&cut_shape, "full cut")
        .expect("full cut");
    let (inc_cut, _) =
        incremental_analytic_properties(&cut_shape, Some(&remapped), "inc cut").expect("inc cut");
    assert!(
        (inc_cut.volume - full_cut.volume).abs() < 1e-4,
        "volume mismatch: inc={} full={}",
        inc_cut.volume,
        full_cut.volume
    );
    for i in 0..3 {
        assert!(
            (inc_cut.centroid[i] - full_cut.centroid[i]).abs() < 1e-4,
            "centroid[{i}] mismatch: inc={} full={}",
            inc_cut.centroid[i],
            full_cut.centroid[i]
        );
    }
    for is_target_checked in [true, false] {
        let checked =
            validate_boolean_geometry(&target_snapshot, &cut_shape, is_target_checked, "cut geom");
        checked.expect("valid cut");
    }
}
