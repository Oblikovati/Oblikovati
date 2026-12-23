// SPDX-License-Identifier: GPL-2.0-only
#![allow(unused_crate_dependencies)]
//! Integration tests of the 2D sketch glyph, dimension, format, and inference wire endpoints.

use oblikovati_api::wire::*;

mod wire_harness;

use wire_harness::Harness;

#[test]
fn constraints_glyphs_dimensions_and_auto_dimension_round_trip() {
    let mut h = Harness::new();
    let sk = h.sketch_id.0 as i64;
    let mut geom = h
        .sketches
        .get(h.sketch_id)
        .expect("sketch")
        .geometry()
        .clone();
    let p0 = geom.points()[0].id;
    let p1 = geom.points()[1].id;
    let c_ground = h.alloc.allocate().expect("cg");
    let c_horiz = h.alloc.allocate().expect("ch");
    let c_dist = h.alloc.allocate().expect("cd");
    let p_dist = h.alloc.allocate().expect("pd");
    geom.add_fix_constraint(c_ground, p0, [0.0, 0.0])
        .expect("fix");
    geom.add_horizontal_constraint(c_horiz, [p0, p1])
        .expect("horizontal");
    geom.add_aligned_distance_constraint(c_dist, [p0, p1], p_dist)
        .expect("dist");
    h.sketches
        .replace_geometry(h.sketch_id, geom)
        .expect("replace");

    let listed: ListConstraintsResult =
        h.call(METHOD_SKETCH_CONSTRAINTS, &SketchArgs { sketch_index: sk });
    // The distance is a dimension, so it is not in this list.
    let rows = listed.constraints.expect("constraints");
    let kinds: Vec<&str> = rows.iter().map(|row| row.kind.as_str()).collect();
    assert_eq!(kinds, ["fix", "horizontalAlign"]);
    assert_eq!(rows[1].entities, Some(vec![p0.0, p1.0]));

    let _: OKResult = h.call(
        METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
        &AllConstraintGlyphsVisibilityArgs {
            sketch_index: sk,
            visible: true,
        },
    );
    let _: OKResult = h.call(
        METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY,
        &ConstraintGlyphVisibilityArgs {
            sketch_index: sk,
            constraint_id: c_ground,
            visible: false,
        },
    );
    let vis: ConstraintGlyphsVisibilityResult = h.call(
        METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY,
        &ConstraintGlyphsVisibilityArgs { sketch_index: sk },
    );
    assert!(vis.shown);
    assert!(vis.hidden_i_ds.unwrap_or_default().contains(&c_ground));

    let _: OKResult = h.call(
        METHOD_SKETCH_MOVE_DIMENSION,
        &MoveSketchDimensionArgs {
            sketch_index: sk,
            dimension_index: 0,
            text_point: Some(vec![5.0, 2.0]),
        },
    );
    let _: OKResult = h.call(
        METHOD_SKETCH_DRIVE_DIMENSION,
        &DriveDimensionArgs {
            sketch_index: sk,
            dimension_index: 0,
            set_limits: true,
            min: 1.0,
            max: 20.0,
            ..Default::default()
        },
    );
    let _: OKResult = h.call(
        METHOD_SKETCH_DRIVE_DIMENSION,
        &DriveDimensionArgs {
            sketch_index: sk,
            dimension_index: 0,
            set_driven: true,
            driven: true,
            ..Default::default()
        },
    );
    let auto: AutoDimensionResult = h.call(
        METHOD_SKETCH_AUTO_DIMENSION,
        &SketchArgs { sketch_index: sk },
    );
    assert!(auto.added >= 0);

    let del_dim: DeleteSketchDimensionResult = h.call(
        METHOD_SKETCH_DELETE_DIMENSION,
        &DeleteSketchDimensionArgs {
            sketch_index: sk,
            dimension_index: 0,
        },
    );
    assert!(del_dim.dof >= 0);

    let del_c: OKResult = h.call(
        METHOD_SKETCH_DELETE_CONSTRAINT,
        &DeleteConstraintArgs {
            sketch_index: sk,
            constraint_index: 0,
        },
    );
    assert!(del_c.ok);
}

#[test]
fn entity_format_modes_custom_line_type_and_inference_round_trip() {
    let mut h = Harness::new();
    let sk = h.sketch_id.0 as i64;
    let line_id = h
        .sketches
        .get(h.sketch_id)
        .expect("sketch")
        .geometry()
        .lines()[0]
        .id
        .0;

    let before: SketchEntityFormatView = h.call(
        METHOD_SKETCH_GET_ENTITY_FORMAT,
        &SketchEntityFormatArgs { entity_id: line_id },
    );
    assert!(!before.has_format);

    let fmt = oblikovati_api::types::SketchEntityFormat {
        line_weight: 0.5,
        ..Default::default()
    };
    let after: SketchEntityFormatView = h.call(
        METHOD_SKETCH_SET_ENTITY_FORMAT,
        &SetSketchEntityFormatArgs {
            entity_id: line_id,
            format: fmt,
        },
    );
    assert!(after.has_format);
    let fetched: SketchEntityFormatView = h.call(
        METHOD_SKETCH_GET_ENTITY_FORMAT,
        &SketchEntityFormatArgs { entity_id: line_id },
    );
    assert!(fetched.has_format);

    let modes: SketchFormatModesView = h.call(
        METHOD_SKETCH_SET_FORMAT_MODES,
        &SketchFormatModesView::default(),
    );
    assert!(!modes.modes.suppress_format_overrides);

    let before_lt: SketchCustomLineTypeResult = h.call(
        METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
        &SketchArgs { sketch_index: sk },
    );
    assert!(!before_lt.loaded);
    let set_lt: SketchCustomLineTypeResult = h.call(
        METHOD_SKETCH_SET_CUSTOM_LINE_TYPE,
        &SetSketchCustomLineTypeArgs {
            sketch_index: sk,
            full_file_name: "acad.lin".into(),
            line_type_name: "DASHED".into(),
            replace_existing: true,
        },
    );
    assert!(set_lt.loaded);
    let got_lt: SketchCustomLineTypeResult = h.call(
        METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
        &SketchArgs { sketch_index: sk },
    );
    assert_eq!(got_lt.line_type_name, "DASHED");

    let opts: InferenceOptionsView =
        h.call(METHOD_SKETCH_GET_INFERENCE_OPTIONS, &serde_json::json!({}));
    let _: InferenceOptionsView = h.call(METHOD_SKETCH_SET_INFERENCE_OPTIONS, &opts);

    let scope: SketchInferenceScopeView = h.call(
        METHOD_SKETCH_GET_INFERENCE_SCOPE,
        &SketchInferenceScopeArgs { sketch_index: sk },
    );
    let updated_scope: SketchInferenceScopeView = h.call(METHOD_SKETCH_SET_INFERENCE_SCOPE, &scope);
    assert_eq!(updated_scope.sketch_index, sk);
}
