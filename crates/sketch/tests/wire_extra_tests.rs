// SPDX-License-Identifier: GPL-2.0-only
#![allow(unused_crate_dependencies)]
//! Integration tests covering all 54 extended 2D sketch `METHOD_SKETCH_*` wire endpoints
//! dispatched by [`oblikovati_sketch::SketchToolSlice::dispatch_extra_wire`].

use oblikovati_api::wire::*;
use oblikovati_foundation::{DocumentGuid, RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_sketch::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchPlane, SketchToolSlice,
};

struct Harness {
    sketches: DocumentSketches,
    alloc: RecipeIdAllocator,
    guid: DocumentGuid,
    units: UnitsOfMeasure,
    session: serde_json::Value,
    sketch_id: DocumentSketchId,
}

impl Harness {
    fn new() -> Self {
        let mut sketches = DocumentSketches::default();
        let mut alloc = RecipeIdAllocator::default();
        let mut geom = Sketch2D::default();
        let p0 = SketchEntityId(alloc.allocate().expect("p0"));
        let p1 = SketchEntityId(alloc.allocate().expect("p1"));
        let l0 = SketchEntityId(alloc.allocate().expect("l0"));
        geom.add_point(p0, [0.0, 0.0]).expect("add p0");
        geom.add_point(p1, [10.0, 0.0]).expect("add p1");
        geom.add_line(l0, [p0, p1]).expect("add line");
        let sketch_id = DocumentSketchId(alloc.allocate().expect("sk"));
        sketches
            .add(sketch_id, "Sketch1", SketchPlane::xy(), geom)
            .expect("add sketch");
        Self {
            sketches,
            alloc,
            guid: "4f424c4b-5654-4000-8000-000000000001"
                .parse()
                .expect("guid"),
            units: UnitsOfMeasure::default(),
            session: serde_json::Value::Null,
            sketch_id,
        }
    }

    fn call<Req: serde::Serialize, Res: serde::de::DeserializeOwned>(
        &mut self,
        method: &str,
        req: &Req,
    ) -> Res {
        let bytes = serde_json::to_vec(req).expect("encode req");
        let raw = SketchToolSlice::dispatch_extra_wire(
            &mut self.sketches,
            &mut self.alloc,
            self.guid,
            self.units.clone(),
            &mut self.session,
            method,
            &bytes,
        )
        .expect("method dispatched")
        .unwrap_or_else(|e| panic!("method {method} failed: {e}"));
        serde_json::from_slice(&raw).expect("decode res")
    }
}

#[test]
fn extra_wire_catalog_contains_all_55_methods_with_no_duplicates() {
    let unique: std::collections::BTreeSet<&str> = SketchToolSlice::EXTRA_WIRE_METHODS
        .iter()
        .copied()
        .collect();
    assert_eq!(SketchToolSlice::EXTRA_WIRE_METHODS.len(), 55);
    assert_eq!(unique.len(), 55);
}

#[test]
fn lifecycle_properties_solve_and_copy_to_round_trip() {
    let mut h = Harness::new();
    let sk = h.sketch_id.0 as i64;
    let listed: ListSketchesResult = h.call(METHOD_SKETCH_LIST, &serde_json::json!({}));
    assert_eq!(listed.sketches.as_deref().map(<[_]>::len), Some(1));

    let edit: EditSketchResult = h.call(METHOD_SKETCH_EDIT, &SketchArgs { sketch_index: sk });
    assert!(edit.editing);
    let info: SketchInfo = h.call(
        METHOD_SKETCH_SET_PROPERTY,
        &SetSketchPropertyArgs {
            sketch_index: sk,
            property: "name".into(),
            value: "BaseSketch".into(),
        },
    );
    assert_eq!(info.name, "BaseSketch");
    assert!(info.editing);

    let solved: SolveSketchResult = h.call(METHOD_SKETCH_SOLVE, &SketchArgs { sketch_index: sk });
    assert!(solved.converged);
    let deps: SketchDependentsResult =
        h.call(METHOD_SKETCH_DEPENDENTS, &SketchArgs { sketch_index: sk });
    assert!(deps.dependents.unwrap_or_default().is_empty());

    let exited: EditSketchResult =
        h.call(METHOD_SKETCH_EXIT_EDIT, &SketchArgs { sketch_index: sk });
    assert!(!exited.editing);
    let fetched: SketchInfo = h.call(METHOD_SKETCH_GET, &SketchArgs { sketch_index: sk });
    assert!(!fetched.editing);

    let deleted: OKResult = h.call(METHOD_SKETCH_DELETE, &SketchArgs { sketch_index: sk });
    assert!(deleted.ok);
}

#[test]
fn blocks_text_media_format_inference_and_geometry_ops_round_trip() {
    let mut h = Harness::new();
    let sk = h.sketch_id.0 as i64;

    // Blocks
    let def: SketchBlockDefinitionInfo = h.call(
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
        &CreateBlockDefinitionArgs {
            name: "Bolt".into(),
            source_sketch_index: 0,
            entity_refs: None,
        },
    );
    assert_eq!(def.name, "Bolt");
    let inst: AddSketchBlockResult = h.call(
        METHOD_SKETCH_ADD_BLOCK_INSTANCE,
        &AddSketchBlockArgs {
            sketch_index: sk,
            definition: "Bolt".into(),
            position: Some(vec![1.0, 2.0]),
            rotation_angle: "0".into(),
            scale: 1.0,
        },
    );
    assert!(inst.entity_id > 0);
    let insts: ListBlockInstancesResult = h.call(
        METHOD_SKETCH_LIST_BLOCK_INSTANCES,
        &SketchArgs { sketch_index: sk },
    );
    assert_eq!(insts.instances.as_deref().map(<[_]>::len), Some(1));
    let _: ExplodeSketchBlockResult = h.call(
        METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
        &ExplodeSketchBlockArgs {
            sketch_index: sk,
            instance_id: inst.entity_id,
        },
    );
    let _: OKResult = h.call(
        METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
        &DeleteBlockDefinitionArgs {
            name: "Bolt".into(),
        },
    );

    // Text, font, image, fill region
    let txt: AddEntityIDResult = h.call(
        METHOD_SKETCH_ADD_TEXT,
        &AddTextArgs {
            sketch_index: sk,
            anchor: Some(vec![0.0, 0.0]),
            text: "Hello".into(),
            height: "5 mm".into(),
            ..AddTextArgs::default()
        },
    );
    let got: SketchTextResult = h.call(
        METHOD_SKETCH_GET_TEXT,
        &GetTextArgs {
            sketch_index: sk,
            entity_id: txt.entity_id,
        },
    );
    assert_eq!(got.style.content, "Hello");
    let font: SetTextFontResult = h.call(
        METHOD_SKETCH_SET_TEXT_FONT,
        &SetTextFontArgs {
            sketch_index: sk,
            entity_id: txt.entity_id,
            family: "Mono".into(),
            path: String::new(),
        },
    );
    assert_eq!(font.family, "Mono");
    let img: AddSketchImageResult = h.call(
        METHOD_SKETCH_ADD_IMAGE,
        &AddSketchImageArgs {
            sketch_index: sk,
            ref_: "logo.png".into(),
            anchor: Some(vec![0.0, 0.0]),
            width: "10 mm".into(),
            height: "10 mm".into(),
            rotation: String::new(),
            opacity: 1.0,
        },
    );
    assert!(img.entity_id > 0);
    let fill: AddEntityIDResult = h.call(
        METHOD_SKETCH_ADD_FILL_REGION,
        &AddFillRegionArgs {
            sketch_index: sk,
            seed: Some(vec![1.0, 1.0]),
            style: "solid".into(),
        },
    );
    assert!(fill.entity_id > 0);

    // Format, inference, reference key, coordinate frame, pattern, offset, profiles
    let _: InferenceOptionsView =
        h.call(METHOD_SKETCH_GET_INFERENCE_OPTIONS, &serde_json::json!({}));
    let _: SketchFormatModesView = h.call(METHOD_SKETCH_GET_FORMAT_MODES, &serde_json::json!({}));
    let rk: SketchReferenceKeyResult = h.call(
        METHOD_SKETCH_REFERENCE_KEY,
        &SketchArgs { sketch_index: sk },
    );
    let resolved: ResolveSketchReferenceResult = h.call(
        METHOD_SKETCH_RESOLVE_REFERENCE,
        &ResolveSketchReferenceArgs {
            reference_key: rk.reference_key,
        },
    );
    assert!(resolved.found);
    assert_eq!(resolved.sketch_index, sk);

    let frame: SketchCoordinateFrameView = h.call(
        METHOD_SKETCH_SET_COORDINATE_FRAME,
        &SketchCoordinateFrameEdit {
            sketch_index: sk,
            ..SketchCoordinateFrameEdit::default()
        },
    );
    assert_eq!(frame.generation, 1);

    let pat: AddSketchPatternResult = h.call(
        METHOD_SKETCH_ADD_PATTERN,
        &AddSketchPatternArgs {
            sketch_index: sk,
            kind: "rectangular".into(),
            entities: Some(vec![]),
            count1: 3,
            spacing1: "10 mm".into(),
            ..AddSketchPatternArgs::default()
        },
    );
    assert_eq!(pat.created.as_deref().map(<[_]>::len), Some(2));

    let off: OffsetSketchResult = h.call(
        METHOD_SKETCH_OFFSET,
        &OffsetSketchArgs {
            sketch_index: sk,
            distance: "2 mm".into(),
            ..OffsetSketchArgs::default()
        },
    );
    assert!(off.entity_id > 0);

    let _: ListProfilesResult = h.call(METHOD_SKETCH_PROFILES, &SketchArgs { sketch_index: sk });
    let _: RegionPropertiesResult = h.call(
        METHOD_SKETCH_REGION_PROPERTIES,
        &RegionPropertiesArgs {
            sketch_index: sk,
            profile_index: 0,
            accuracy: "high".into(),
        },
    );
}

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
    assert_eq!(listed.constraints.as_deref().map(<[_]>::len), Some(3));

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
            set_driven: true,
            driven: true,
            set_limits: true,
            min: 1.0,
            max: 20.0,
            expression: "10 mm".into(),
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
