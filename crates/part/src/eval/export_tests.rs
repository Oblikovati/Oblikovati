// SPDX-License-Identifier: GPL-2.0-only
//! Exported files read back through the kernel readers with the size of the model.
use super::{EvaluatedPart, PartEvaluationService};

#[path = "export_mesh_tests.rs"]
mod mesh_files;

use crate::{PartFeatureSlice, document::PartDocument};
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkdeiges::iges_control::IgesControlReader;
use martensite_tkdestep::step_control::StepControlReader;
use martensite_tkernel::message::ProgressRange;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;
use martensite_tkxsbase::{if_select::IFSelectReturnStatus, xs_control::XSControlReaderOps};
use oblikovati_api::wire::{
    ExportRequest, ExportResponse, METHOD_BODY_LIST, METHOD_BREP_CREATE_PRIMITIVE,
    METHOD_FEATURES_ADD,
};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

const IDENTITY: [f64; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

/// Two separate blocks of 2 x 2 x 2 cm and 1 x 1 x 1 cm, with their body keys.
fn two_blocks() -> (EvaluatedPart, Vec<String>) {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Export");
    let mut eval = PartEvaluationService::new();
    let mut call = |method, request: Value| -> Value {
        let reply =
            PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, method, &request.to_string());
        serde_json::from_str(&reply.unwrap()).unwrap()
    };
    for (min, max) in [([0, 0, 0], [2, 2, 2]), ([5, 0, 0], [6, 1, 1])] {
        let block = json!({"kind": "block", "min": min, "max": max});
        let handle = call(METHOD_BREP_CREATE_PRIMITIVE, block)["handle"].clone();
        let args = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
        call(METHOD_FEATURES_ADD, args);
    }
    let bodies = call(METHOD_BODY_LIST, json!({}))["bodies"].clone();
    let keys = bodies.as_array().unwrap().iter();
    let keys = keys
        .map(|b| b["key"].as_str().unwrap().to_owned())
        .collect();
    (eval.evaluate(&mut doc).unwrap(), keys)
}

fn request(format: &str, options: &[(&str, &str)], body_keys: &[String]) -> ExportRequest {
    let options = options.iter().map(|(k, v)| ((*k).into(), (*v).into()));
    ExportRequest {
        format: format.into(),
        options: Some(options.collect()),
        body_keys: Some(body_keys.to_vec()),
        ..ExportRequest::default()
    }
}

/// Read `bytes` with `reader` and return the shape in millimetres.
fn read_back(mut reader: impl XSControlReaderOps, bytes: &[u8], extension: &str) -> Shape {
    let file = tempfile::Builder::new()
        .suffix(extension)
        .tempfile()
        .unwrap();
    std::fs::write(file.path(), bytes).unwrap();
    let status = reader.read_file(file.path().to_str().unwrap()).unwrap();
    assert_eq!(status, IFSelectReturnStatus::RetDone);
    reader.transfer_roots(&ProgressRange::default()).unwrap();
    reader.xs_reader().one_shape()
}

fn count(shape: &Shape, kind: ShapeEnum) -> usize {
    let mut explorer = Explorer::new(shape, kind, ShapeEnum::Shape).unwrap();
    let mut total = 0;
    while explorer.more() {
        total += 1;
        explorer.next().unwrap();
    }
    total
}

fn volume(shape: &Shape) -> f64 {
    let mut props = GProps::new();
    BRepGProp::volume_properties(shape, &mut props, true, false, false).unwrap();
    props.mass()
}

#[test]
fn step_and_iges_solids_read_back_with_exact_millimetre_volume() {
    let (part, keys) = two_blocks();
    let (bytes, reply) = part
        .export_bodies(&request("step", &[], &[]), "Export")
        .unwrap();
    assert_eq!(reply, ExportResponse::default());
    let step = read_back(StepControlReader::new().unwrap(), &bytes, ".step");
    assert_eq!(count(&step, ShapeEnum::Solid), 2);
    assert!((volume(&step) - 9000.0).abs() < 1e-6, "{}", volume(&step));

    let one = part.export_bodies(&request("iges", &[], &keys[1..]), "Export");
    let iges = read_back(IgesControlReader::new().unwrap(), &one.unwrap().0, ".igs");
    assert_eq!(count(&iges, ShapeEnum::Solid), 1);
    assert!((volume(&iges) - 1000.0).abs() < 1e-6, "{}", volume(&iges));
}

#[test]
fn an_iges_assembly_has_the_solids_of_each_component_at_its_place() {
    let (part, _) = two_blocks();
    let paths = ["Export:1", "Export:2"].map(|name| [name.to_owned()]);
    let mut poses = [IDENTITY; 2];
    poses[1][3] = 20.0;
    let placed = [0, 1].map(|index| (paths[index].as_slice(), &poses[index], &part));
    let file = EvaluatedPart::export_placed(&placed, &request("iges", &[], &[]), "Pairs");
    let (bytes, _) = file.unwrap();
    let iges = read_back(IgesControlReader::new().unwrap(), &bytes, ".igs");
    assert_eq!(count(&iges, ShapeEnum::Solid), 4);
    let mut props = GProps::new();
    BRepGProp::volume_properties(&iges, &mut props, true, false, false).unwrap();
    assert!((props.mass() - 18000.0).abs() < 1e-6, "{}", props.mass());
    // One part has its center at (8 * 1 + 1 * 5.5) / 9 cm; the second is 20 cm away.
    let center = props.centre_of_mass().x();
    assert!((center - 115.0).abs() < 1e-6, "{center}");
}

#[test]
fn translator_options_change_the_written_file() {
    let (part, keys) = two_blocks();
    let encode = |format, options: &[_]| {
        let one = request(format, options, &keys[..1]);
        part.export_bodies(&one, "Export").unwrap()
    };
    let (ap242, _) = encode("step", &[("schema", "ap242")]);
    assert!(String::from_utf8(ap242).unwrap().contains("AP242"));
    let (surfaces, _) = encode("iges", &[("representation", "surfaces")]);
    let faces = read_back(IgesControlReader::new().unwrap(), &surfaces, ".igs");
    assert_eq!(count(&faces, ShapeEnum::Solid), 0);
    assert_eq!(count(&faces, ShapeEnum::Face), 6);

    let (binary, reply) = encode("stl", &[]);
    assert_eq!((reply.triangle_count, binary.len()), (12, 84 + 12 * 50));
    let (ascii, reply) = encode("stl", &[("encoding", "ascii")]);
    assert_eq!(reply.triangle_count, 12);
    let text = String::from_utf8(ascii).unwrap();
    let vertices = text.lines().filter_map(|l| l.trim().strip_prefix("vertex"));
    let numbers = vertices.flat_map(str::split_whitespace);
    let largest = numbers
        .map(|n| n.parse::<f64>().unwrap())
        .fold(0.0, f64::max);
    assert_eq!(largest, 20.0, "2 cm is 20 mm");
    let (gltf_json, reply) = encode("gltf", &[]);
    assert_eq!(reply.triangle_count, 12);
    let gltf: Value = serde_json::from_slice(&gltf_json).unwrap();
    assert_eq!(gltf["asset"]["version"], "2.0");
    let (gltf_bin, reply) = encode("gltf", &[("encoding", "binary")]);
    assert_eq!(reply.triangle_count, 12);
    assert!(gltf_bin.starts_with(b"glTF"));
}

#[test]
fn unsupported_requests_name_the_wrong_value() {
    let (part, _) = two_blocks();
    let refuse = |request: &ExportRequest| {
        let error = part.export_bodies(request, "Export").unwrap_err();
        error.to_string()
    };
    assert!(refuse(&request("dxf", &[], &[])).contains("dxf"));
    assert!(refuse(&request("gltf", &[("encoding", "ascii")], &[])).contains("ascii"));
    assert!(refuse(&request("obj", &[("encoding", "ascii")], &[])).contains("encoding"));
    assert!(refuse(&request("step", &[("unit", "in")], &[])).contains("unit"));
    assert!(refuse(&request("iges", &[("representation", "mesh")], &[])).contains("mesh"));
    assert!(refuse(&request("stl", &[], &["beef".into()])).contains("beef"));
    let ultra = ExportRequest {
        resolution: "ultra".into(),
        ..request("stl", &[], &[])
    };
    assert!(refuse(&ultra).contains("ultra"));
}
