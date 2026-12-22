// SPDX-License-Identifier: GPL-2.0-only
//! Exported files read back through the kernel readers with the size of the model.
use super::{EvaluatedPart, PartEvaluationService};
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
}

#[test]
fn obj_triangles_enclose_the_exact_millimetre_volume() {
    let (part, keys) = two_blocks();
    let encode = |keys| {
        part.export_bodies(&request("obj", &[], keys), "Export")
            .unwrap()
    };
    let (all, reply) = encode(&[]);
    assert_eq!(reply.triangle_count, 24);
    assert!(
        (obj_volume(&all) - 9000.0).abs() < 1e-3,
        "{}",
        obj_volume(&all)
    );
    let (one, reply) = encode(&keys[1..]);
    assert_eq!(reply.triangle_count, 12);
    assert!(
        (obj_volume(&one) - 1000.0).abs() < 1e-3,
        "{}",
        obj_volume(&one)
    );
}

/// The signed volume of the triangles: it is positive only when each face points outward.
fn obj_volume(bytes: &[u8]) -> f64 {
    let text = std::str::from_utf8(bytes).unwrap();
    let points: Vec<Vec<f64>> = statements(text, "v ")
        .map(|line| line.map(|word| word.parse().unwrap()).collect())
        .collect();
    let corner = |word: &str| {
        let index = word.split('/').next().unwrap().parse::<usize>().unwrap();
        &points[index - 1]
    };
    statements(text, "f ")
        .map(|line| {
            let [a, b, c] = line.map(corner).collect::<Vec<_>>()[..] else {
                panic!("a face without three corners");
            };
            let cross = |i: usize, j: usize| b[i] * c[j] - b[j] * c[i];
            (a[0] * cross(1, 2) + a[1] * cross(2, 0) + a[2] * cross(0, 1)) / 6.0
        })
        .sum()
}

fn statements<'a>(
    text: &'a str,
    tag: &'a str,
) -> impl Iterator<Item = std::str::SplitWhitespace<'a>> {
    let lines = text.lines().filter_map(move |line| line.strip_prefix(tag));
    lines.map(str::split_whitespace)
}

#[test]
fn unsupported_requests_name_the_wrong_value() {
    let (part, _) = two_blocks();
    let refuse = |request: &ExportRequest| {
        let error = part.export_bodies(request, "Export").unwrap_err();
        error.to_string()
    };
    assert!(refuse(&request("3mf", &[], &[])).contains("3mf"));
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
