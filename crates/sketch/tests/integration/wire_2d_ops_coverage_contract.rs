// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 wire contract tests for 2D `SketchToolSlice` geometry, patterns, offsets, blocks, and DXF.

use std::collections::BTreeMap;

use super::wire_2d_coverage_contract::{
    WireEnv2D, add_ent2d, call2d, err2d, new_env, override_color,
};
use oblikovati_api::wire::*;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, WorkPlaneOrigin};
use serde_json::json;

fn assert_entities_and_handles(e: &mut WireEnv2D) -> u64 {
    let (s, m_add) = (e.id, METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY);
    let pid = add_ent2d(
        e,
        json!({"sketchIndex": s, "kind": "point", "points": [[3.0, 4.0]]}),
    );
    let _cv = add_ent2d(
        e,
        json!({"sketchIndex": s, "kind": "controlspline", "points": [[0.0, 0.0], [1.0, 2.0], [3.0, 1.0]]}),
    );
    let sp = add_ent2d(
        e,
        json!({"sketchIndex": s, "kind": "spline", "points": [[0.0, 0.0], [1.5, 2.0], [3.0, 0.5]]}),
    );
    let rect: AddSketchEntityResult = call2d(
        e,
        m_add,
        &json!({"sketchIndex": s, "kind": "rectangle", "closed": true, "points": [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]]}),
    );
    assert_eq!(rect.entity_i_ds.as_deref().map(<[_]>::len), Some(4));
    assert!(err2d(e, m_add, &json!({"sketchIndex": s, "kind": "bogus"})).contains("bogus"));
    assert!(err2d(e, m_add, &json!({"sketchIndex": s, "kind": "point"})).contains("point"));
    let h1: SplineHandleInfo = call2d(
        e,
        METHOD_SKETCH_SET_SPLINE_HANDLE,
        &json!({"sketchIndex": s, "spline": sp, "active": true, "weight": 2.0, "tangent": [1.0, 1.0]}),
    );
    let h2: SplineHandleInfo = call2d(
        e,
        METHOD_SKETCH_SET_SPLINE_HANDLE,
        &json!({"sketchIndex": s, "spline": sp, "fitPointIndex": 1}),
    );
    assert!(h1.handle_id > 0 && h2.handle_id > 0 && (h1.weight - 2.0).abs() < 1e-9);
    pid
}

fn assert_projection_and_refs(e: &mut WireEnv2D, pid: u64) {
    let sid = e.id;
    let ring = vec![
        [0.0; 3],
        [2.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [0.0, 3.0, 0.0],
        [0.0; 3],
    ];
    e.ses.set_host_brep_polylines(BTreeMap::from([(
        "e:0".into(),
        vec![vec![[0.0; 3], [2.0, 0.0, 0.0]], ring],
    )]));
    let refs = ["origin".into(), "e:0".into(), format!("entity:{pid}")];
    let pr: ProjectGeometryResult = call2d(
        e,
        METHOD_SKETCH_PROJECT,
        &json!({"sketchIndex": sid, "refs": refs}),
    );
    let miss: ResolveSketchReferenceResult = call2d(
        e,
        METHOD_SKETCH_RESOLVE_REFERENCE,
        &json!({"referenceKey": "missing"}),
    );
    assert!(pr.created.unwrap().len() == 4 && !miss.found);
}

fn assert_patterns_and_offsets(e: &mut WireEnv2D, pid: u64) {
    let sid = e.id;
    let cid = add_ent2d(
        e,
        json!({"sketchIndex": sid, "kind": "circle", "points": [[5.0, 5.0]], "radius": "2 cm"}),
    );
    let aid = add_ent2d(
        e,
        json!({"sketchIndex": sid, "kind": "arc", "points": [[0.0, 0.0], [3.0, 0.0], [0.0, 3.0]]}),
    );
    let cp: AddSketchPatternResult = call2d(
        e,
        METHOD_SKETCH_ADD_PATTERN,
        &json!({"sketchIndex": sid, "kind": "circular", "entities": [cid], "count": 4, "angle": "180 deg", "center": [1.0, 1.0]}),
    );
    let rp: AddSketchPatternResult = call2d(
        e,
        METHOD_SKETCH_ADD_PATTERN,
        &json!({"sketchIndex": sid, "kind": "rectangular", "entities": [cid], "count1": 2, "count2": 2, "spacing1": "1 cm", "spacing2": "0.5 in", "dir1": [1.0, 0.0], "dir2": [0.0, 1.0]}),
    );
    let off: OffsetSketchResult = call2d(
        e,
        METHOD_SKETCH_OFFSET,
        &json!({"sketchIndex": sid, "entities": [cid, aid], "distance": "5 mm"}),
    );
    assert!(
        cp.created.unwrap().len() == 3
            && rp.created.unwrap().len() == 3
            && off.created.unwrap().len() == 2
    );
    let bad = json!({"sketchIndex": sid, "entity": pid, "distance": "1 mm"});
    assert!(err2d(e, METHOD_SKETCH_OFFSET, &bad).contains("arc"));
}

fn assert_lifecycle_and_copy(e: &mut WireEnv2D) -> i64 {
    let sid = e.id;
    for (p, v) in [
        ("visible", "false"),
        ("visible", "1"),
        ("shared", "true"),
        ("shared", "0"),
        ("deferUpdates", "true"),
        ("color", "#1A2B3C"),
        ("lineType", "DASH"),
        ("lineWeight", "0.5"),
    ] {
        let req = SetSketchPropertyArgs {
            sketch_index: sid,
            property: p.into(),
            value: v.into(),
        };
        let info: SketchInfo = call2d(e, METHOD_SKETCH_SET_PROPERTY, &req);
        assert_eq!(info.index, sid);
    }
    let bad = json!({"sketchIndex": sid, "property": "bad"});
    assert!(err2d(e, METHOD_SKETCH_SET_PROPERTY, &bad).contains("bad"));
    let xz = DocumentSketchId(e.ids.allocate().expect("xz"));
    e.sk.add_on_origin_plane(xz, "SkXZ", WorkPlaneOrigin::XZ, Sketch2D::default())
        .expect("xz");
    let list: ListSketchesResult = call2d(e, METHOD_SKETCH_LIST, &json!({}));
    let deps: SketchDependentsResult = call2d(
        e,
        METHOD_SKETCH_DEPENDENTS,
        &SketchArgs { sketch_index: sid },
    );
    let cp_req = json!({"sourceIndex": sid, "targetIndex": xz.0, "position": [2.0, 3.0]});
    let cp: CopySketchResult = call2d(e, METHOD_SKETCH_COPY_TO, &cp_req);
    assert!(list.sketches.unwrap().iter().any(|i| i.plane == "XZ"));
    assert!(!deps.dependents.unwrap().is_empty() && cp.count > 0);
    xz.0 as i64
}

fn assert_blocks_roundtrip(e: &mut WireEnv2D, dst: i64) {
    let sid = e.id;
    let lid =
        e.sk.get(DocumentSketchId(sid as u64))
            .unwrap()
            .geometry()
            .lines()[0]
            .id
            .0;
    let col = Some(std::boxed::Box::new(override_color()));
    let def_req = json!({"name": "Rib", "sourceSketchIndex": sid, "entityRefs": [lid]});
    let def: SketchBlockDefinitionInfo = call2d(e, METHOD_SKETCH_BLOCK_DEFINITION_CREATE, &def_req);
    let dc_req = SetBlockDefinitionColorArgs {
        name: def.name,
        color: col.clone(),
    };
    let dc: SketchBlockDefinitionInfo =
        call2d(e, METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR, &dc_req);
    let inst_req = json!({"sketchIndex": dst, "definition": dc.name, "scale": 2.0});
    let inst: AddSketchBlockResult = call2d(e, METHOD_SKETCH_ADD_BLOCK_INSTANCE, &inst_req);
    let ic_req = SetBlockInstanceColorArgs {
        sketch_index: dst,
        instance_id: inst.entity_id,
        color: col,
    };
    let ic: SketchBlockInfo = call2d(e, METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR, &ic_req);
    let exp_req = json!({"sketchIndex": dst, "instanceId": ic.id});
    let exp: ExplodeSketchBlockResult = call2d(e, METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE, &exp_req);
    assert!(!exp.entity_refs.unwrap().is_empty());
}

fn assert_frame_and_dxf(e: &mut WireEnv2D, dst: i64) {
    let sid = e.id;
    let fr = json!({
        "sketchIndex": sid,
        "origin": {"position": [1.0, 2.0, 0.0]},
        "alignment": {"axis": "-Y", "axisIsX": false, "reverse": true}
    });
    let pv: SketchCoordinateFrameView = call2d(e, METHOD_SKETCH_PREVIEW_COORDINATE_FRAME, &fr);
    let sv: SketchCoordinateFrameView = call2d(e, METHOD_SKETCH_SET_COORDINATE_FRAME, &fr);
    let dxf_p = std::env::temp_dir().join(format!("obk_dxf_{}.dxf", std::process::id()));
    let ex: ExportDXFResult = call2d(e, METHOD_EXPORT_DXF, &json!({"path": dxf_p}));
    let im: ImportDXFResult = call2d(e, METHOD_IMPORT_DXF, &json!({"path": dxf_p, "plane": "YZ"}));
    let _ = std::fs::remove_file(&dxf_p);
    let ed: EditSketchResult = call2d(e, METHOD_SKETCH_EDIT, &SketchArgs { sketch_index: dst });
    let dl: OKResult = call2d(e, METHOD_SKETCH_DELETE, &SketchArgs { sketch_index: dst });
    assert!(pv.generation == 0 && sv.generation == 1 && ex.entity_count > 0 && im.entity_count > 0);
    assert!(ed.editing && dl.ok);
}

#[test]
fn geometry_patterns_offsets_lifecycle_and_exchange_contract() {
    let mut e = new_env();
    let pid = assert_entities_and_handles(&mut e);
    assert_projection_and_refs(&mut e, pid);
    assert_patterns_and_offsets(&mut e, pid);
    let dst = assert_lifecycle_and_copy(&mut e);
    assert_blocks_roundtrip(&mut e, dst);
    assert_frame_and_dxf(&mut e, dst);
}
