// SPDX-License-Identifier: GPL-2.0-only
//! `import`, `derive`, and the refusal of `decal` (#4308).
use super::test_args_fixture::{Fixture, fixture};
use crate::{
    feature::{
        derived_part::DeriveMirrorPlane, imported_model::ImportedFileKind,
        part::PartFeatureDefinition,
    },
    features::PartFeatureSlice,
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT};
use serde_json::{Value, json};
use std::path::PathBuf;

const BASE: &str = "/parts/base.opd";

fn box_part(height: &str) -> Fixture {
    let mut part = fixture();
    part.add("extrude", json!({ "sketchIndex": 0, "distance": height }));
    part
}

/// A part that can derive from a box of 1 x 1 x 2 cm.
fn target() -> Fixture {
    let mut part = fixture();
    part.doc
        .register_derived_source(BASE, &box_part("20 mm").doc);
    part
}

fn edit(part: &mut Fixture, args: Value) -> Result<String, String> {
    let id = part.doc.features().features().last().unwrap().id().0;
    let request = json!({ "id": id, "args": args }).to_string();
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &request)
        .map_err(|cause| cause.to_string())
}

#[test]
fn a_derived_part_has_the_scaled_body_of_its_source() {
    let mut part = target();
    let reply = part.add("derive", json!({ "sourcePath": BASE, "scale": 2.0 }));
    assert_eq!(
        (&reply["name"], &reply["healthy"]),
        (&json!("Derive1"), &json!(true))
    );
    part.assert_volume(16.0);
    edit(
        &mut part,
        json!({ "scale": null, "mirror": true, "mirrorPlane": "YZ" }),
    )
    .unwrap();
    part.assert_volume(2.0);
    let PartFeatureDefinition::DerivedPart(derived) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(derived.mirror_plane(), Some(DeriveMirrorPlane::YZ));
    assert_eq!(derived.source_name(), "base.opd");
}

/// The cache of the evaluation must not keep the body of the old source.
#[test]
fn a_changed_source_changes_the_derived_body() {
    let mut part = target();
    part.add("derive", json!({ "sourcePath": BASE }));
    part.assert_volume(2.0);
    part.doc
        .register_derived_source(BASE, &box_part("30 mm").doc);
    part.assert_volume(3.0);
    assert_eq!(part.doc.derived_source_paths(), [BASE]);
    let links = part.doc.derived_links();
    assert!(links.into_values().eq([BASE]), "one linked feature");
}

#[test]
fn a_derive_refuses_what_it_cannot_make() {
    let mut part = target();
    let base = json!({ "sourcePath": BASE });
    let cases = [
        ("sourcePath", json!("/parts/other.opd")),
        ("sourcePath", json!("  ")),
        ("sourcePath", json!(4)),
        ("style", json!("SingleComposite")),
        ("scale", json!(0.0)),
        ("scale", json!("2")),
        ("mirror", json!("yes")),
        ("mirrorPlane", json!("YZ")),
        ("includeSketches", json!(true)),
    ];
    for (key, value) in cases {
        part.assert_refused("derive", &base, key, value);
    }
}

/// Give `part` the source and derive it.
fn derive_from(source: &Fixture) -> (Fixture, Value) {
    let mut part = fixture();
    part.doc.register_derived_source(BASE, &source.doc);
    let reply = part.try_add("derive", json!({ "sourcePath": BASE }));
    (part, reply.unwrap())
}

#[test]
fn a_derived_part_joins_the_solids_of_its_source() {
    let mut source = box_part("20 mm");
    source.add_box();
    let (mut part, reply) = derive_from(&source);
    assert_eq!(reply["healthy"], true, "{reply}");
    part.assert_volume(2.0);

    // Bodies that do not touch are one body under SingleSolid.
    let mut source = box_part("20 mm");
    let away = json!({ "translation": [5.0, 0.0, 0.0], "bodyIndex": 1 });
    source.add_box();
    source.add("moveBody", away);
    let (mut part, reply) = derive_from(&source);
    assert_eq!(reply["healthy"], true, "{reply}");
    part.assert_volume(4.0);
    assert_eq!(
        part.eval
            .evaluate(&mut part.doc)
            .unwrap()
            .evaluation()
            .ordered_bodies()
            .count(),
        1
    );

    // MaintainSolids preserves each source solid as its own body with stable IDs.
    let mut multi = fixture();
    multi.doc.register_derived_source(BASE, &source.doc);
    let reply = multi.add(
        "derive",
        json!({ "sourcePath": BASE, "style": "MaintainSolids" }),
    );
    assert_eq!(reply["healthy"], true, "{reply}");
    let evaluated = multi.eval.evaluate(&mut multi.doc).unwrap();
    let keys_both: Vec<Vec<u8>> = evaluated
        .evaluation()
        .ordered_bodies()
        .map(|b| {
            b.body_reference_key(evaluated.scope(), evaluated.document_guid())
                .unwrap()
                .to_vec()
        })
        .collect();
    assert_eq!(keys_both.len(), 2);
    assert_ne!(keys_both[0], keys_both[1]);

    // Withholding the first source body must not shift the second body's derived ID.
    let src_eval = source.eval.evaluate(&mut source.doc).unwrap();
    let first_src_key = crate::kernel::body_queries::hex_key(
        src_eval
            .evaluation()
            .ordered_bodies()
            .next()
            .unwrap()
            .body_reference_key(src_eval.scope(), src_eval.document_guid())
            .unwrap(),
    );
    source
        .doc
        .set_export_objects(std::collections::BTreeMap::from([(
            format!("solid:{first_src_key}"),
            false,
        )]));
    let mut only_second = fixture();
    only_second.doc.register_derived_source(BASE, &source.doc);
    let reply = only_second.add(
        "derive",
        json!({ "sourcePath": BASE, "style": "MaintainSolids" }),
    );
    assert_eq!(reply["healthy"], true, "{reply}");
    let eval_one = only_second.eval.evaluate(&mut only_second.doc).unwrap();
    let keys_one: Vec<Vec<u8>> = eval_one
        .evaluation()
        .ordered_bodies()
        .map(|b| {
            b.body_reference_key(eval_one.scope(), eval_one.document_guid())
                .unwrap()
                .to_vec()
        })
        .collect();
    assert_eq!(keys_one.len(), 1);
    assert_eq!(keys_one[0], keys_both[1]);
}

/// The features of the source keep the identity of the source in their selections (#4424).
#[test]
fn a_derived_part_has_the_features_that_select_an_entity() {
    let mut source = box_part("20 mm");
    let edge = source.edge([1.0, 0.0, 1.0]);
    source.add("chamfer", json!({ "edgeRefs": [edge], "distance": "5 mm" }));
    let volume = source.volume();
    assert!(volume < 1.9, "{volume}");
    let (mut part, reply) = derive_from(&source);
    assert_eq!(reply["healthy"], true, "{reply}");
    part.assert_volume(volume);
    // The source of the next part is a derived part.
    derive_from(&part).0.assert_volume(volume);
}

#[test]
fn a_source_with_a_sick_feature_is_named() {
    let mut source = box_part("20 mm");
    let edge = source.edge([1.0, 0.0, 1.0]);
    let large = json!({ "edgeRefs": [edge], "distance": "50 mm" });
    let made = source.try_add("chamfer", large).unwrap();
    assert_eq!(made["healthy"], false, "{made}");
    let (_, reply) = derive_from(&source);
    let reason = reply["reason"].as_str().unwrap();
    assert!(
        reason.contains("Chamfer1") && reason.contains("has an error"),
        "{reason}"
    );
}

#[test]
fn only_a_derive_request_names_a_source_part() {
    let mut part = target();
    let source = |part: &Fixture, method: &str, request: Value| {
        PartFeatureSlice::derived_source_request(&part.doc, method, &request.to_string())
    };
    let args = json!({ "sourcePath": BASE });
    let import = json!({ "kind": "import", "args": args });
    assert_eq!(source(&part, METHOD_FEATURES_ADD, import), None);
    part.add("derive", args.clone());
    let id = part.doc.features().features().last().unwrap().id().0;
    let edit = json!({ "id": id, "args": args });
    assert_eq!(
        source(&part, METHOD_FEATURES_EDIT, edit).as_deref(),
        Some(BASE)
    );
    let missing = json!({ "id": 900, "args": args });
    assert_eq!(source(&part, METHOD_FEATURES_EDIT, missing), None);
    assert_eq!(source(&part, "features.get", json!({ "id": id })), None);
}

/// A tetrahedron with legs of 10 file units.
fn stl_file(name: &str) -> PathBuf {
    let corners = ["0 0 0", "10 0 0", "0 10 0", "0 0 10"];
    let facets = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]].map(|facet| {
        let corners = facet.map(|corner| format!("vertex {}\n", corners[corner]));
        format!(
            "facet normal 0 0 0\nouter loop\n{}endloop\nendfacet\n",
            corners.concat()
        )
    });
    let text = format!("solid tetra\n{}endsolid tetra\n", facets.concat());
    let path = std::env::temp_dir().join(format!("oblikovati_{}_{name}", std::process::id()));
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn an_import_reads_its_file_and_an_edit_changes_the_units() {
    let path = stl_file("tetra.stl");
    let mut part = fixture();
    let reply = part.add(
        "import",
        json!({ "sourcePath": path, "stlUnits": "centimeter" }),
    );
    assert_eq!(reply["healthy"], true, "{reply}");
    assert_eq!(
        (&reply["name"], &reply["bodies"]),
        (&json!("Import1"), &json!(1))
    );
    let scale = |part: &Fixture| match part.last() {
        PartFeatureDefinition::ImportedModel(model) => (model.file_kind(), model.unit_scale()),
        other => panic!("{other:?}"),
    };
    assert_eq!(scale(&part), (ImportedFileKind::Stl, 1.0));
    edit(&mut part, json!({ "unitScale": null, "stlUnits": "inch" })).unwrap();
    assert_eq!(scale(&part), (ImportedFileKind::Stl, 2.54));
    let error = edit(&mut part, json!({ "stlUnits": "foot" })).unwrap_err();
    std::fs::remove_file(path).unwrap();
    assert!(error.contains("stlUnits \"foot\""), "{error}");
}

#[test]
fn an_import_refuses_what_it_cannot_read() {
    let path = stl_file("refused.stl");
    let mut part = fixture();
    let base = json!({ "sourcePath": path });
    let cases = [
        ("sourcePath", json!("/no/such.stl")),
        ("sourcePath", json!("/no/such.dwg")),
        ("fileKind", json!("Iges")),
        ("importMode", json!("ReferenceModel")),
        ("stlUnits", json!("mile")),
        ("unitScale", json!(-1.0)),
        ("bodyNames", json!(["Solid1"])),
    ];
    for (key, value) in cases {
        part.assert_refused("import", &base, key, value);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_feature_with_a_source_file_has_no_scalars_to_edit() {
    let mut part = target();
    part.add("derive", json!({ "sourcePath": BASE }));
    let id = part.doc.features().features().last().unwrap().id().0;
    let request = json!({ "id": id, "scalars": [{ "index": 0, "value": "2" }] }).to_string();
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    let error = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &request);
    let error = error.unwrap_err().to_string();
    assert!(error.contains("edit derive with 1 scalars"), "{error}");
}
