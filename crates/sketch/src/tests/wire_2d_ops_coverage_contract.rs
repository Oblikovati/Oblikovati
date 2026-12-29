// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 wire contract tests for 2D `SketchToolSlice` geometry, patterns, offsets, blocks, and DXF.

use std::collections::BTreeMap;

use super::wire_2d_coverage_contract::{
    WireEnv2D, call2d, draw_arc2d, draw_circle2d, draw2d, err2d, new_env, override_color,
};
use crate::{DocumentSketchId, Sketch2D, WorkPlaneOrigin};
use oblikovati_api::wire::*;
use serde_json::json;

fn assert_entities_and_handles(e: &mut WireEnv2D) -> u64 {
    let s = e.id;
    let pid = draw2d(e, |geometry, [point, ..]| {
        geometry.add_point(point, [3.0, 4.0]).expect("point");
        point
    });
    let sp = draw2d(e, |geometry, [p0, p1, p2, spline]| {
        for (id, at) in [(p0, [0.0, 0.0]), (p1, [1.5, 2.0]), (p2, [3.0, 0.5])] {
            geometry.add_defining_point(id, at).expect("fit point");
        }
        geometry
            .add_interpolation_spline(spline.0, vec![p0, p1, p2], false, "")
            .expect("spline");
        spline
    });
    let h1: SplineHandleInfo = call2d(
        e,
        METHOD_SKETCH_SET_SPLINE_HANDLE,
        &json!({"sketchIndex": s, "spline": sp, "active": true, "weight": 2.0, "tangent": [1.0, 1.0]}),
    );
    let h2: SplineHandleInfo = call2d(
        e,
        METHOD_SKETCH_SET_SPLINE_HANDLE,
        &json!({"sketchIndex": s, "spline": sp, "active": true, "fitPointIndex": 1}),
    );
    assert!(h1.handle_id > 0 && h2.handle_id > 0 && (h1.weight - 2.0).abs() < 1e-9);
    assert_handle_deactivates(e, sp);
    pid
}

/// `active: false` takes the handle away, thus the fit point can get a new one (#4430).
fn assert_handle_deactivates(e: &mut WireEnv2D, spline: u64) {
    let s = e.id;
    let args = |active: bool| json!({"sketchIndex": s, "spline": spline, "fitPointIndex": 1, "active": active});
    let taken = err2d(e, METHOD_SKETCH_SET_SPLINE_HANDLE, &args(true));
    assert!(!taken.is_empty(), "a second handle on the same fit point");
    let off: SplineHandleInfo = call2d(e, METHOD_SKETCH_SET_SPLINE_HANDLE, &args(false));
    assert_eq!(off.handle_id, 0);
    let again: SplineHandleInfo = call2d(e, METHOD_SKETCH_SET_SPLINE_HANDLE, &args(true));
    assert!(again.handle_id > 0);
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
    let cid = draw_circle2d(e, [5.0, 5.0], 2.0);
    let aid = draw_arc2d(e, 3.0, false);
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
    let xz_index = e.sk.wire_index(xz).expect("position");
    let list: ListSketchesResult = call2d(e, METHOD_SKETCH_LIST, &json!({}));
    let deps: SketchDependentsResult = call2d(
        e,
        METHOD_SKETCH_DEPENDENTS,
        &SketchArgs { sketch_index: sid },
    );
    let cp_req = json!({"sourceIndex": sid, "targetIndex": xz_index, "position": [2.0, 3.0]});
    let cp: CopySketchResult = call2d(e, METHOD_SKETCH_COPY_TO, &cp_req);
    assert!(list.sketches.unwrap().iter().any(|i| i.plane == "XZ"));
    assert!(!deps.dependents.unwrap().is_empty() && cp.count > 0);
    xz_index
}

fn assert_blocks_roundtrip(e: &mut WireEnv2D, dst: i64) {
    let sid = e.id;
    let lid = e.sk.at_wire_index(sid).unwrap().geometry().lines()[0].id.0;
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

fn assert_dxf_and_delete(e: &mut WireEnv2D, dst: i64) {
    let dxf_p = std::env::temp_dir().join(format!("obk_dxf_{}.dxf", std::process::id()));
    let ex: ExportDXFResult = call2d(e, METHOD_EXPORT_DXF, &json!({"path": dxf_p}));
    let im: ImportDXFResult = call2d(e, METHOD_IMPORT_DXF, &json!({"path": dxf_p, "plane": "YZ"}));
    let _ = std::fs::remove_file(&dxf_p);
    let ed: EditSketchResult = call2d(e, METHOD_SKETCH_EDIT, &SketchArgs { sketch_index: dst });
    let dl: OKResult = call2d(e, METHOD_SKETCH_DELETE, &SketchArgs { sketch_index: dst });
    assert!(ex.entity_count > 0 && im.entity_count > 0);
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
    assert_dxf_and_delete(&mut e, dst);
}
