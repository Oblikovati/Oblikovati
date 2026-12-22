// SPDX-License-Identifier: GPL-2.0-only
//! Real parameter-driven part and a drawing that references it (zero legacy crate deps).
use oblikovati_drawing::{DrawingBaseViewDefinition, DrawingCodec, DrawingDocument};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{
    EvaluatedPart, PartCodec, PartDocument, PartEvaluationService, PartFeatureDefinition,
    PartFeatureSlice,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use oblikovati_storage::RawDocumentPackage;
use std::path::{Path, PathBuf};

pub fn build_parametric_part() -> (PartDocument, EvaluatedPart, Vec<u8>) {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "PrismPart");
    let _ = doc.add_user_parameter("depth", "2 cm").unwrap();
    let sketch = rect_sketch(4.0, 3.0);
    let sid = doc
        .add_sketch("Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    let policy = oblikovati_drawing::modelling_policy();
    let regions = doc.discover_sketch_profiles(sid, policy).unwrap();
    let mut eval = PartEvaluationService::with_policy(policy);
    let req = serde_json::json!({
        "kind": "extrude",
        "args": {
            "name": "Extrude1",
            "sketchIndex": sid.0,
            "distance": "depth",
            "operation": "newBody"
        }
    });
    if PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, "features.add", &req.to_string())
        .is_err()
    {
        let def =
            PartFeatureDefinition::extrude_new_body(sid, regions[0].selection(), 2.0, 0.0).unwrap();
        doc.append_feature("Extrude1", def).unwrap();
    }
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let fid = doc.features().features()[0].id();
    let edges = evaluated.subentity_reference_keys(fid).unwrap();
    let first_edge = edges.into_iter().next().unwrap_or_default();
    (doc, evaluated, first_edge)
}

fn rect_sketch(w: f64, h: f64) -> Sketch2D {
    let mut sk = Sketch2D::default();
    let (p1, p2, p3, p4) = (
        SketchEntityId(101),
        SketchEntityId(102),
        SketchEntityId(103),
        SketchEntityId(104),
    );
    sk.add_point(p1, [0.0, 0.0]).unwrap();
    sk.add_point(p2, [w, 0.0]).unwrap();
    sk.add_point(p3, [w, h]).unwrap();
    sk.add_point(p4, [0.0, h]).unwrap();
    sk.add_line(SketchEntityId(111), [p1, p2]).unwrap();
    sk.add_line(SketchEntityId(112), [p2, p3]).unwrap();
    sk.add_line(SketchEntityId(113), [p3, p4]).unwrap();
    sk.add_line(SketchEntityId(114), [p4, p1]).unwrap();
    sk
}

pub fn saved_drawing(folder: &Path) -> PathBuf {
    let source = folder.join("model.opd");
    let (part, _, _) = build_parametric_part();
    std::fs::write(&source, PartCodec::save_opd(&part).unwrap()).unwrap();
    let mut drawing = DrawingDocument::new();
    drawing.set_model_reference("model.opd").unwrap();
    drawing
        .add_base_view_definition(
            0,
            DrawingBaseViewDefinition::new(
                "Front",
                oblikovati_api::types::BASE_VIEW_FRONT,
                1.,
                [210., 148.5],
            )
            .unwrap(),
        )
        .unwrap();
    let package = DrawingCodec::encode(&drawing, None).unwrap();
    let file = folder.join("drawing.odd");
    std::fs::write(&file, package.encode().unwrap()).unwrap();
    file
}

pub fn assert_saved_view(path: &Path) {
    let pkg = RawDocumentPackage::decode(&std::fs::read(path).unwrap()).unwrap();
    let doc = DrawingCodec::decode(DocumentId::new(1).unwrap(), &pkg).unwrap();
    let saved = DrawingCodec::decode_saved_views(&pkg, &doc)
        .unwrap()
        .expect("expected saved view geometry");
    assert_eq!(saved.views.len(), 1);
    assert!(!saved.views[0].lines.is_empty(), "expected projected lines");
}
