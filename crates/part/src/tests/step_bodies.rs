// SPDX-License-Identifier: GPL-2.0-only
//! A STEP file gives solids, surface shells, or a refusal (#4377).
use crate::{
    PartCodec, PartDocument, PartEvaluationService, PartFeatureSlice,
    kernel::{
        PrismMeshOptions,
        body_queries::hex_key,
        export::{ExportFormat, StepSchema, encode_shapes},
        step_bodies::separate_bodies,
    },
};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp::Explorer,
    topods::{Compound, Shape, Shell},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Point3;
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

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

fn first(solid: &Shape, kind: ShapeEnum) -> Shape {
    let found = Explorer::new(solid, kind, ShapeEnum::Shape).unwrap();
    found.current().clone()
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

fn column(bodies: &Value, key: &str) -> Vec<Value> {
    let bodies = bodies.as_array().unwrap().iter();
    bodies.map(|body| body[key].clone()).collect()
}

#[test]
fn each_solid_of_a_file_is_one_body() {
    let bodies = import(&StepFile::new("one_solid", &[&cube(0.0)])).unwrap();
    assert_eq!(column(&bodies, "solid"), [true], "{bodies}");
    assert_eq!(column(&bodies, "faces"), [6], "{bodies}");
    let bodies = import(&StepFile::new("solids", &[&cube(0.0), &tube()])).unwrap();
    assert_eq!(column(&bodies, "name"), ["Solid1", "Solid2"], "{bodies}");
    assert_eq!(column(&bodies, "solid"), [true, true], "{bodies}");
    assert_eq!(column(&bodies, "faces"), [6, 3], "{bodies}");
}

#[test]
fn a_shell_file_gives_a_surface_body() {
    for (label, shell, faces) in [
        ("box", open_shell(&cube(0.0), 5), 5),
        ("tube", open_shell(&tube(), 1), 1),
    ] {
        let bodies = import(&StepFile::new(label, &[&shell])).unwrap();
        assert_eq!(column(&bodies, "name"), ["Srf1"], "{label}");
        assert_eq!(column(&bodies, "kind"), ["surface"], "{label}: {bodies}");
        assert_eq!(column(&bodies, "solid"), [false], "{label}: {bodies}");
        assert_eq!(column(&bodies, "faces"), [faces], "{label}: {bodies}");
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
fn two_shells_are_two_surfaces() {
    let shells = [open_shell(&cube(0.0), 5), open_shell(&cube(3.0), 4)];
    let bodies = import(&StepFile::new("two", &[&shells[0], &shells[1]])).unwrap();
    assert_eq!(column(&bodies, "name"), ["Srf1", "Srf2"], "{bodies}");
    assert_eq!(column(&bodies, "faces"), [5, 4], "{bodies}");
    let surface = json!("surface");
    assert_eq!(column(&bodies, "kind"), [surface.clone(), surface]);
}

/// The text of a STEP file with a name for each entity. The names of one kind of entity go to it in
/// their sequence. The sequence of the kinds in the file is not constant.
fn named_file(shapes: &[&Shape], names: &[(&str, &str)]) -> String {
    let format = ExportFormat::Step {
        schema: StepSchema::Ap214,
    };
    let file = encode_shapes(shapes, format, "part").unwrap();
    let mut text = String::from_utf8(file.bytes).unwrap();
    let mut ends = BTreeMap::new();
    for (entity, name) in names {
        let from = ends.get(entity).copied().unwrap_or(0);
        let start = text[from..].find(&format!("{entity}('")).expect(entity);
        let open = from + start + entity.len() + 2;
        let close = open + text[open..].find('\'').unwrap();
        text.replace_range(open..close, name);
        let moved = |end: &mut usize| *end = *end + name.len() - (close - open);
        ends.values_mut().filter(|end| **end > open).for_each(moved);
        let _ = ends.insert(entity, open);
    }
    text
}

const SOLID: &str = "MANIFOLD_SOLID_BREP";
const SURFACE: &str = "SHELL_BASED_SURFACE_MODEL";

#[test]
fn a_name_in_the_file_goes_to_its_body() {
    let text = named_file(&[&cube(0.0)], &[(SOLID, "Bracket")]);
    let bodies = import(&StepFile::from_bytes("bracket", text.as_bytes())).unwrap();
    assert_eq!(column(&bodies, "name"), ["Bracket"]);
    let text = named_file(&[&open_shell(&cube(0.0), 5)], &[(SURFACE, "Skin")]);
    let bodies = import(&StepFile::from_bytes("skin", text.as_bytes())).unwrap();
    assert_eq!(column(&bodies, "name"), ["Skin"]);
}

/// Only one of the solids has a name, and the name does not go to the other one.
#[test]
fn a_mixed_file_gives_its_solids_and_then_its_surfaces_with_their_names() {
    let shapes = [open_shell(&cube(6.0), 5), cube(0.0), tube()];
    let shapes: Vec<_> = shapes.iter().collect();
    let text = named_file(&shapes, &[(SOLID, ""), (SOLID, "Pin"), (SURFACE, "Skin")]);
    let file = StepFile::from_bytes("mixed", text.as_bytes());
    let bodies = import(&file).unwrap();
    assert_eq!(
        column(&bodies, "name"),
        ["Solid1", "Pin", "Skin"],
        "{bodies}"
    );
    assert_eq!(column(&bodies, "faces"), [6, 3, 5], "{bodies}");
    assert_eq!(column(&bodies, "solid"), [true, true, false], "{bodies}");
    assert_eq!(
        import(&file).unwrap(),
        bodies,
        "the result is the same again"
    );
}

fn wire(part: &mut (PartDocument, PartEvaluationService), method: &str, args: &Value) -> Value {
    let (doc, eval) = part;
    let reply = PartFeatureSlice::dispatch_wire(doc, eval, method, &args.to_string());
    serde_json::from_str(&reply.unwrap()).unwrap()
}

fn target() -> (PartDocument, PartEvaluationService) {
    let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Target");
    (doc, PartEvaluationService::new())
}

#[test]
fn the_name_of_the_user_is_before_the_name_in_the_file() {
    let names = [(SOLID, "Bracket"), (SOLID, "Pin")];
    let text = named_file(&[&cube(0.0), &tube()], &names);
    let file = StepFile::from_bytes("rename", text.as_bytes());
    let mut part = target();
    let import = json!({"kind": "import", "args": {"sourcePath": file.0}});
    wire(&mut part, METHOD_FEATURES_ADD, &import);
    let mut rename = |name: &str| {
        let args = json!({"bodyIndex": 1, "name": name});
        wire(&mut part, METHOD_BODY_RENAME, &args)["name"].clone()
    };
    assert_eq!(rename("Axle"), "Axle");
    assert_eq!(rename(""), "Pin");

    // The part keeps the file, thus the names are there after a save and with a new feature.
    let mut doc = PartCodec::load_opd(&PartCodec::save_opd(&part.0).unwrap()).unwrap();
    let mut eval = PartEvaluationService::new();
    let list = |doc: &mut PartDocument, eval: &mut PartEvaluationService| {
        let part = eval.evaluate(doc).unwrap();
        let rows = PartFeatureSlice::body_rows(doc, &part).unwrap();
        let names = rows.into_iter().map(|row| row.name);
        names.collect::<Vec<_>>()
    };
    assert_eq!(list(&mut doc, &mut eval), ["Bracket", "Pin"]);
    let again = json!({"kind": "import", "args": {"sourcePath": file.0}}).to_string();
    PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_ADD, &again).unwrap();
    let names = list(&mut doc, &mut eval);
    assert_eq!(names, ["Bracket", "Pin", "Bracket", "Pin"]);
}

/// Combine two imported solids by the names that the file gives them.
fn combine_named(label: &str, names: [&str; 2]) -> Result<Vec<Value>, String> {
    let shapes = [cube(0.0), cube(0.5)];
    let text = named_file(&[&shapes[0], &shapes[1]], &names.map(|name| (SOLID, name)));
    let file = StepFile::from_bytes(label, text.as_bytes());
    let mut part = target();
    let import = json!({"kind": "import", "args": {"sourcePath": file.0}});
    wire(&mut part, METHOD_FEATURES_ADD, &import);
    let args = json!({"baseBody": names[0], "toolBodies": [names[1]], "operation": "Join"});
    let combine = json!({"kind": "combine", "args": args}).to_string();
    let (doc, eval) = &mut part;
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_ADD, &combine)
        .map_err(|cause| cause.to_string())?;
    let list = wire(&mut part, METHOD_BODY_LIST, &json!({}));
    Ok(column(&list["bodies"], "solid"))
}

#[test]
fn a_command_finds_a_body_by_the_name_in_the_file() {
    assert_eq!(combine_named("pair", ["Bracket", "Pin"]).unwrap(), [true]);
}

/// The first of two bodies with one name would be a guess.
#[test]
fn a_name_of_two_bodies_is_refused() {
    let refusal = combine_named("twins", ["Bolt", "Bolt"]).unwrap_err();
    assert!(refusal.contains("got 2 bodies"), "{refusal}");
}

#[test]
fn the_import_reply_tells_about_surfaces_beside_solids() {
    let (solid, shell) = (cube(0.0), open_shell(&cube(3.0), 5));
    let cases: [(&[&Shape], i64, bool, bool); 3] = [
        (&[&shell, &solid], 2, true, true),
        (&[&solid, &tube()], 2, true, false),
        (&[&shell], 1, false, false),
    ];
    for (shapes, count, is_solid, is_mixed) in cases {
        let bytes = std::fs::read(&StepFile::new("reply", shapes).0).unwrap();
        let (mut doc, mut eval) = target();
        let args = json!({"path": "reply.step", "format": "step"}).to_string();
        let reply = PartFeatureSlice::import_file(&mut doc, &mut eval, &args, bytes).unwrap();
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["bodyCount"], count, "{reply}");
        assert_eq!(reply["solid"], is_solid, "{reply}");
        let warning = reply["warnings"][0].as_str().unwrap_or_default();
        assert_eq!(
            warning.contains("1 solid(s) and 1 surface"),
            is_mixed,
            "{reply}"
        );
    }
}

#[test]
fn faces_without_a_shell_are_not_lost_beside_other_bodies() {
    let builder = BRepBuilder::default();
    let mut file = Compound::default();
    builder.make_compound(&mut file);
    let loose = first(&tube(), ShapeEnum::Face);
    for shape in [&cube(0.0), &cube(3.0), &loose] {
        builder.add(&mut file, shape).unwrap();
    }
    let bodies = separate_bodies(&Shape::from(file)).unwrap();
    let faces_of = |body: &Shape| {
        let faces = Explorer::new(body, ShapeEnum::Face, ShapeEnum::Shape);
        faces.unwrap().count()
    };
    assert_eq!(bodies.iter().map(faces_of).collect::<Vec<_>>(), [6, 6, 1]);
}

/// The faces beside a sole solid would make its volume and its faces wrong.
#[test]
fn a_face_without_a_shell_does_not_go_into_the_only_solid() {
    let builder = BRepBuilder::default();
    let mut file = Compound::default();
    builder.make_compound(&mut file);
    let loose = first(&tube(), ShapeEnum::Face);
    for shape in [&cube(0.0), &loose] {
        builder.add(&mut file, shape).unwrap();
    }
    let bodies = separate_bodies(&Shape::from(file)).unwrap();
    let kinds = bodies.iter().map(|body| body.shape_type().unwrap());
    let kinds: Vec<_> = kinds.collect();
    assert_eq!(kinds, [ShapeEnum::Solid, ShapeEnum::Compound]);
    let bodies = import(&StepFile::new("loose", &[&cube(0.0), &loose])).unwrap();
    assert_eq!(column(&bodies, "solid"), [true, false], "{bodies}");
    assert_eq!(column(&bodies, "faces"), [6, 1], "{bodies}");
}

/// A part with the bodies of one import: a solid, another solid, and two surfaces.
fn part_of_four_bodies(label: &str) -> (PartDocument, PartEvaluationService) {
    let shapes = [
        cube(0.0),
        cube(3.0),
        open_shell(&cube(6.0), 5),
        open_shell(&cube(9.0), 4),
    ];
    let file = StepFile::new(label, &shapes.each_ref());
    let mut part = target();
    let import = json!({"kind": "import", "args": {"sourcePath": file.0}});
    wire(&mut part, METHOD_FEATURES_ADD, &import);
    part
}

#[test]
fn work_surfaces_have_the_names_of_the_body_list() {
    let mut part = part_of_four_bodies("work_surfaces");
    let list = wire(&mut part, METHOD_WORK_SURFACES_LIST, &json!({}));
    assert_eq!(
        column(&list["surfaces"], "name"),
        ["Srf1", "Srf2"],
        "{list}"
    );
    let bodies = wire(&mut part, METHOD_BODY_LIST, &json!({}));
    let names = column(&bodies["bodies"], "name");
    assert_eq!(names[2..], ["Srf1", "Srf2"], "{bodies}");
}

#[test]
fn a_design_view_hides_each_body_of_an_import() {
    let mut part = part_of_four_bodies("design_view");
    let bodies = wire(&mut part, METHOD_BODY_LIST, &json!({}));
    let second = bodies["bodies"][1]["key"].clone();
    let views = wire(&mut part, METHOD_PART_DESIGN_VIEWS_LIST, &json!({}));
    let copy = json!({"sourceId": views["views"][0]["id"], "name": "Second"});
    let view = wire(&mut part, METHOD_PART_DESIGN_VIEWS_COPY, &copy)["view"]["id"].clone();
    wire(
        &mut part,
        METHOD_PART_DESIGN_VIEWS_ACTIVATE,
        &json!({"id": view}),
    );
    let hide = json!({"id": view, "bodyKeys": [second], "visible": false});
    let reply = wire(
        &mut part,
        METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY,
        &hide,
    );
    assert_eq!(reply["view"]["hiddenBodyKeys"], json!([second]), "{reply}");
}

#[test]
fn delete_body_removes_the_body_at_its_index() {
    let mut part = part_of_four_bodies("delete_body");
    let before = wire(&mut part, METHOD_BODY_LIST, &json!({}));
    let kept = |list: &Value| column(&list["bodies"], "faces");
    assert_eq!(kept(&before), [6, 6, 5, 4]);
    wire(&mut part, METHOD_BODY_DELETE, &json!({"bodyIndex": 2}));
    let after = wire(&mut part, METHOD_BODY_LIST, &json!({}));
    assert_eq!(kept(&after), [6, 6, 4], "{after}");
}

#[test]
fn a_file_of_only_curves_is_refused() {
    let file = StepFile::new("curve", &[&first(&cube(0.0), ShapeEnum::Edge)]);
    let expected = "expected a solid or a surface shell";
    let refusal = import(&file).unwrap_err();
    assert!(refusal.contains(expected), "{refusal}");
}

/// An imported body has certified limits, thus the features of the part can change it (#4378).
#[test]
fn a_shell_feature_opens_an_imported_solid() {
    let text = named_file(&[&cube(0.0)], &[(SOLID, "Case")]);
    let file = StepFile::from_bytes("shell_feature", text.as_bytes());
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
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let rows = PartFeatureSlice::body_rows(&doc, &evaluated).unwrap();
    assert_eq!(rows[0].name, "Case", "the changed body keeps its name");
    let volume = evaluated.all_body_volumes().unwrap()[0].2;
    let expected = 1.0 - 0.8 * 0.8 * 0.9;
    assert!((volume - expected).abs() < 1e-6, "{volume} != {expected}");
}
