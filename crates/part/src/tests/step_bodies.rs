// SPDX-License-Identifier: GPL-2.0-only
//! A STEP file gives solids, surface shells, or a refusal (#4377).
use crate::{
    PartDocument, PartEvaluationService, PartFeatureSlice,
    kernel::{
        PrismMeshOptions,
        body_queries::hex_key,
        export::{ExportFormat, StepSchema, encode_shapes},
        step_bodies::inspect_step,
    },
};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp::Explorer,
    topods::{Shape, Shell},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Point3;
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};
use std::path::PathBuf;

fn cube(at: f64) -> Shape {
    let from = Point3::new(at, 0.0, 0.0);
    let to = Point3::new(at + 1.0, 1.0, 1.0);
    let mut maker = BRepPrimAPIMakeBox::from_points(from, to).unwrap();
    Shape::from(maker.solid().unwrap())
}

fn tube() -> Shape {
    let mut maker = BRepPrimAPIMakeCylinder::new(1.0, 3.0);
    Shape::from(maker.solid().unwrap())
}

/// A shell of the first `faces` faces of a solid.
fn open_shell(solid: &Shape, faces: usize) -> Shape {
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let all = Explorer::new(solid, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    all.take(faces)
        .for_each(|face| builder.add(&mut shell, &face).unwrap());
    shell.into()
}

fn first_edge(solid: &Shape) -> Shape {
    let edges = Explorer::new(solid, ShapeEnum::Edge, ShapeEnum::Shape).unwrap();
    edges.current().clone()
}

struct StepFile(PathBuf);

impl StepFile {
    fn new(label: &str, shapes: &[&Shape]) -> Self {
        let format = ExportFormat::Step {
            schema: StepSchema::Ap214,
        };
        let file = encode_shapes(shapes, format, "part").unwrap();
        Self::from_bytes(label, &file.bytes)
    }

    fn from_bytes(label: &str, bytes: &[u8]) -> Self {
        let name = format!("oblikovati_step_{}_{label}.step", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, bytes).unwrap();
        Self(path)
    }
}

impl Drop for StepFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The bodies of a new part after the import of `file`, or the reply of a sick feature.
fn import(file: &StepFile) -> Result<Value, String> {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Target");
    let mut eval = PartEvaluationService::new();
    let mut call = |method: &str, args: Value| {
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, method, &args.to_string())
            .map_err(|cause| cause.to_string())
    };
    let args = json!({"kind": "import", "args": {"sourcePath": file.0}});
    let added = call(METHOD_FEATURES_ADD, args)?;
    let list: Value = serde_json::from_str(&call(METHOD_BODY_LIST, json!({}))?).unwrap();
    // A sick feature stays in the tree with its cause, and gives no body.
    let bodies = list["bodies"].as_array().filter(|found| !found.is_empty());
    bodies.map(|found| json!(found)).ok_or(added)
}

#[test]
fn a_solid_file_still_gives_a_solid() {
    let file = StepFile::new("solid", &[&cube(0.0), &cube(2.0)]);
    let names = inspect_step(&file.0).unwrap();
    assert_eq!(names.solid_names, ["Solid1", "Solid2"]);
    assert!(names.shell_names.is_empty());
    let bodies = import(&StepFile::new("one_solid", &[&cube(0.0)])).unwrap();
    assert_eq!(bodies[0]["solid"], true, "{bodies}");
    assert_eq!(bodies[0]["faces"], 6, "{bodies}");
}

#[test]
fn a_shell_file_gives_a_surface_body() {
    for (label, shell, faces) in [
        ("box", open_shell(&cube(0.0), 5), 5),
        ("tube", open_shell(&tube(), 1), 1),
    ] {
        let file = StepFile::new(label, &[&shell]);
        let names = inspect_step(&file.0).unwrap();
        assert!(names.solid_names.is_empty(), "{label}");
        assert_eq!(names.shell_names, ["Srf1"], "{label}");
        let bodies = import(&file).unwrap();
        assert_eq!(bodies.as_array().map(Vec::len), Some(1), "{label}");
        assert_eq!(bodies[0]["kind"], "surface", "{label}: {bodies}");
        assert_eq!(bodies[0]["solid"], false, "{label}: {bodies}");
        assert_eq!(bodies[0]["faces"], faces, "{label}: {bodies}");
    }
}

#[test]
fn a_surface_without_a_name_is_not_called_a_solid() {
    let file = StepFile::new("label", &[&open_shell(&cube(0.0), 5)]);
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Target");
    let mut eval = PartEvaluationService::new();
    let mut call = |method: &str, args: Value| {
        let reply = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, method, &args.to_string());
        serde_json::from_str::<Value>(&reply.unwrap()).unwrap()
    };
    let args = json!({"kind": "import", "args": {"sourcePath": file.0}});
    call(METHOD_FEATURES_ADD, args);
    let shown = call(
        METHOD_BODY_SET_VISIBLE,
        json!({"bodyIndex": 0, "visible": true}),
    );
    assert_eq!(shown["name"], "Srf1", "{shown}");
    let cleared = call(METHOD_BODY_RENAME, json!({"bodyIndex": 0, "name": ""}));
    assert_eq!(cleared["name"], "Srf1", "{cleared}");
}

#[test]
fn two_shells_keep_their_faces_and_get_two_names() {
    let shells = [open_shell(&cube(0.0), 5), open_shell(&cube(3.0), 4)];
    let file = StepFile::new("two", &[&shells[0], &shells[1]]);
    assert_eq!(inspect_step(&file.0).unwrap().shell_names, ["Srf1", "Srf2"]);
    let bodies = import(&file).unwrap();
    assert_eq!(bodies[0]["faces"], 9, "{bodies}");
    assert_eq!(bodies[0]["kind"], "surface", "{bodies}");
}

#[test]
fn a_name_in_the_file_goes_to_its_body() {
    let format = ExportFormat::Step {
        schema: StepSchema::Ap214,
    };
    let named = |shape: &Shape, entity: &str, name: &str| {
        let file = encode_shapes(&[shape], format, "part").unwrap();
        let text = String::from_utf8(file.bytes).unwrap();
        let start = text.find(&format!("{entity}('")).expect(entity);
        let open = start + entity.len() + 2;
        let close = open + text[open..].find('\'').unwrap();
        let text = format!("{}{name}{}", &text[..open], &text[close..]);
        inspect_step(&StepFile::from_bytes(name, text.as_bytes()).0).unwrap()
    };
    let solid = named(&cube(0.0), "MANIFOLD_SOLID_BREP", "Bracket");
    assert_eq!(solid.solid_names, ["Bracket"]);
    let shell = open_shell(&cube(0.0), 5);
    let shell = named(&shell, "SHELL_BASED_SURFACE_MODEL", "Skin");
    assert_eq!(shell.shell_names, ["Skin"]);
}

#[test]
fn a_file_of_only_curves_is_refused() {
    let file = StepFile::new("curve", &[&first_edge(&cube(0.0))]);
    let expected = "expected a solid or a surface shell";
    assert!(inspect_step(&file.0).unwrap_err().contains(expected));
    let refusal = import(&file).unwrap_err();
    assert!(refusal.contains(expected), "{refusal}");
}

/// An imported body has certified limits, thus the features of the part can change it (#4378).
#[test]
fn a_shell_feature_opens_an_imported_solid() {
    let file = StepFile::new("shell_feature", &[&cube(0.0)]);
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Target");
    let mut eval = PartEvaluationService::new();
    let add = |doc: &mut PartDocument, eval: &mut PartEvaluationService, args: Value| {
        let args = args.to_string();
        let reply = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_ADD, &args);
        let reply: Value = serde_json::from_str(&reply.unwrap()).unwrap();
        assert_eq!(reply["healthy"], true, "{reply}");
    };
    let import = json!({"kind": "import", "args": {"sourcePath": file.0}});
    add(&mut doc, &mut eval, import);
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let options = PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.25,
    };
    let slot = evaluated.live_body_slots()[0];
    let face = hex_key(&evaluated.tessellate_body(slot, options).unwrap()[0].key);
    let shell = json!({"kind": "shell", "args": {"faceRefs": [face], "thickness": "1 mm"}});
    add(&mut doc, &mut eval, shell);
    let volume = eval.evaluate(&mut doc).unwrap().all_body_volumes().unwrap()[0].2;
    let expected = 1.0 - 0.8 * 0.8 * 0.9;
    assert!((volume - expected).abs() < 1e-6, "{volume} != {expected}");
}
