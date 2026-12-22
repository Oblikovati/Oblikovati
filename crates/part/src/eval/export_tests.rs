// SPDX-License-Identifier: GPL-2.0-only
//! Exported files read back through the kernel readers with the size of the model.
use super::{EvaluatedPart, PartEvaluationService};
use crate::{ExportFormat, PartFeatureSlice, document::PartDocument};
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkdeiges::iges_control::IgesControlReader;
use martensite_tkdestep::step_control::StepControlReader;
use martensite_tkernel::message::ProgressRange;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;
use martensite_tkxsbase::{if_select::IFSelectReturnStatus, xs_control::XSControlReaderOps};
use oblikovati_api::wire::{METHOD_BODY_LIST, METHOD_BREP_CREATE_PRIMITIVE, METHOD_FEATURES_ADD};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};
use std::collections::BTreeMap;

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

fn format(name: &str, options: &[(&str, &str)]) -> ExportFormat {
    let options: BTreeMap<_, _> = options
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    ExportFormat::from_wire(name, "", &options).unwrap()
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
    let all = part
        .export_bodies(&[], format("step", &[]), "Export")
        .unwrap();
    assert_eq!(all.triangle_count, 0);
    let step = read_back(StepControlReader::new().unwrap(), &all.bytes, ".step");
    assert_eq!(count(&step, ShapeEnum::Solid), 2);
    assert!((volume(&step) - 9000.0).abs() < 1e-6, "{}", volume(&step));

    let one = part.export_bodies(&keys[1..], format("iges", &[]), "Export");
    let iges = read_back(
        IgesControlReader::new().unwrap(),
        &one.unwrap().bytes,
        ".igs",
    );
    assert_eq!(count(&iges, ShapeEnum::Solid), 1);
    assert!((volume(&iges) - 1000.0).abs() < 1e-6, "{}", volume(&iges));
}

#[test]
fn translator_options_change_the_written_file() {
    let (part, keys) = two_blocks();
    let encode = |format| part.export_bodies(&keys[..1], format, "Export").unwrap();
    let ap242 = encode(format("step", &[("schema", "ap242")])).bytes;
    assert!(String::from_utf8(ap242).unwrap().contains("AP242"));
    let surfaces = encode(format("iges", &[("representation", "surfaces")])).bytes;
    let faces = read_back(IgesControlReader::new().unwrap(), &surfaces, ".igs");
    assert_eq!(count(&faces, ShapeEnum::Solid), 0);
    assert_eq!(count(&faces, ShapeEnum::Face), 6);

    let binary = encode(format("stl", &[]));
    assert_eq!(
        (binary.triangle_count, binary.bytes.len()),
        (12, 84 + 12 * 50)
    );
    let ascii = encode(format("stl", &[("encoding", "ascii")]));
    assert_eq!(ascii.triangle_count, 12);
    let text = String::from_utf8(ascii.bytes).unwrap();
    let vertices = text.lines().filter_map(|l| l.trim().strip_prefix("vertex"));
    let numbers = vertices.flat_map(str::split_whitespace);
    let largest = numbers
        .map(|n| n.parse::<f64>().unwrap())
        .fold(0.0, f64::max);
    assert_eq!(largest, 20.0, "2 cm is 20 mm");
}

#[test]
fn unsupported_requests_name_the_wrong_value() {
    let refuse = |name, resolution, options: &[(&str, &str)]| {
        let options = options.iter().map(|(k, v)| ((*k).into(), (*v).into()));
        let error = ExportFormat::from_wire(name, resolution, &options.collect());
        error.unwrap_err().to_string()
    };
    assert!(refuse("3mf", "", &[]).contains("3mf"));
    assert!(refuse("stl", "ultra", &[]).contains("ultra"));
    assert!(refuse("step", "", &[("unit", "in")]).contains("unit"));
    assert!(refuse("iges", "", &[("representation", "mesh")]).contains("mesh"));
    let (part, _) = two_blocks();
    let error = part.export_bodies(&["beef".into()], format("stl", &[]), "Export");
    assert!(error.unwrap_err().to_string().contains("beef"));
    assert!(part.export_warnings().is_empty());
}
