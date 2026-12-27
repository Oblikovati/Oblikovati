// SPDX-License-Identifier: GPL-2.0-only
//! `analysis.massProperties` over an Assembly (`includeAssembly`, `overrides`) and over open
//! surface bodies (`shellThicknessCm`).

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

pub(crate) const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

pub(crate) fn at_x(x: f64) -> [f64; 16] {
    let mut matrix = IDENTITY;
    matrix[3] = x;
    matrix
}

/// Create a part with one 2 x 2 x 2 cm block whose lower corner is the origin.
pub(crate) fn create_block_part(host: &dyn Caller, name: &str, output_type: Option<&str>) -> u64 {
    let id = create_document(host, "part", name);
    let block = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
    let handle = call(host, METHOD_BREP_CREATE_PRIMITIVE, block)["handle"].clone();
    let mut args = json!({"bodyHandle": handle});
    if let Some(kind) = output_type {
        args["outputType"] = json!(kind);
    }
    let feature = json!({"kind": "nonParametricBaseFeature", "args": args});
    call(host, METHOD_FEATURES_ADD, feature);
    id
}

pub(crate) fn create_document(host: &dyn Caller, kind: &str, name: &str) -> u64 {
    let args = json!({"type": kind, "name": name});
    let reply = call(host, METHOD_DOCUMENTS_CREATE, args);
    reply["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("document ID in {reply}"))
}

pub(crate) fn place(host: &dyn Caller, document: u64, name: &str, transform: [f64; 16]) -> u64 {
    let args = json!({"document": document, "name": name, "transform": transform});
    let reply = call(host, METHOD_ASSEMBLY_PLACE, args);
    reply["occurrence"]["id"].as_u64().unwrap()
}

fn rollup(host: &dyn Caller, extra: Value) -> Value {
    let mut args = json!({"includeAssembly": true});
    let extra = extra.as_object().unwrap().clone();
    args.as_object_mut().unwrap().extend(extra);
    call(host, METHOD_ANALYSIS_MASS_PROPERTIES, args)
}

fn assert_num(reply: &Value, key: &str, expected: f64) {
    let actual = reply[key]
        .as_f64()
        .unwrap_or_else(|| panic!("{key} in {reply}"));
    let limit = 1e-7 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= limit,
        "{key}: {actual} != {expected}"
    );
}

#[test]
fn assembly_rollup_places_nested_parts_and_skips_excluded_occurrences() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let part = create_block_part(&host, "Block", None);
    let sub = create_document(&host, "assembly", "Sub");
    place(&host, part, "Block:1", at_x(4.0));
    create_document(&host, "assembly", "Top");
    place(&host, part, "Block:1", IDENTITY);
    // The nested block is at x = 4 + 4, thus the two centroids are at 1 cm and 9 cm.
    place(&host, sub, "Sub:1", at_x(4.0));
    let far = place(&host, part, "Block:2", at_x(100.0));
    let excluded = json!({"id": far, "excluded": true});
    call(&host, METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, excluded);

    let mass = rollup(&host, json!({"densityGCm3": 2.0}));
    assert_num(&mass, "massG", 32.0);
    assert_num(&mass, "volumeMm3", 16_000.0);
    assert_num(&mass, "densityGCm3", 2.0);
    assert_num(&mass, "centroidXMm", 50.0);
    // Each 16 g cube has m·s²/6 = 10.6667 g·cm²; the 4 cm arms add 2·16·16 across X.
    assert_num(&mass, "inertiaXxGmm2", 100.0 * 2.0 * 64.0 / 6.0);
    assert_num(&mass, "inertiaYyGmm2", 100.0 * (2.0 * 64.0 / 6.0 + 512.0));

    let plain = json!({"densityGCm3": 2.0});
    let error = call_err(&host, METHOD_ANALYSIS_MASS_PROPERTIES, plain);
    assert!(error.contains("Part"), "{error}");
}

#[test]
fn overrides_give_mass_to_virtual_and_lumped_occurrences() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let part = create_block_part(&host, "Block", None);
    create_document(&host, "assembly", "Top");
    let block = place(&host, part, "Block:1", IDENTITY);
    let paint = json!({"name": "Grease", "transform": at_x(10.0)});
    call(&host, METHOD_ASSEMBLY_ADD_VIRTUAL, paint);
    assert_num(&rollup(&host, json!({})), "massG", 8.0);

    // The centroid is in the frame of the component: Grease is at x = 10 cm + 20 mm.
    let grease = json!({"occurrenceKey": "Grease", "massG": 24.0, "centroidMm": [20, 0, 0]});
    let mass = rollup(&host, json!({"overrides": [grease]}));
    assert_num(&mass, "massG", 32.0);
    assert_num(&mass, "centroidXMm", (8.0 * 10.0 + 24.0 * 120.0) / 32.0);

    let lump = json!({
        "occurrenceKey": block.to_string(), "massG": 5.0, "centroidMm": [0, 0, 0],
        "inertiaGmm2": [100, 200, 300, 0, 0, 0],
    });
    let mass = rollup(&host, json!({"overrides": [lump.clone()]}));
    assert_num(&mass, "massG", 5.0);
    assert_num(&mass, "volumeMm3", 0.0);
    assert_num(&mass, "inertiaZzGmm2", 300.0);

    let request = |overrides: Value| json!({"includeAssembly": true, "overrides": overrides});
    let mut unknown = lump.clone();
    unknown["occurrenceKey"] = json!("Missing:1");
    let error = call_err(
        &host,
        METHOD_ANALYSIS_MASS_PROPERTIES,
        request(json!([unknown])),
    );
    assert!(error.contains("Missing:1"), "{error}");
    let mut negative = lump.clone();
    negative["massG"] = json!(-1.0);
    let error = call_err(
        &host,
        METHOD_ANALYSIS_MASS_PROPERTIES,
        request(json!([negative])),
    );
    assert!(error.contains("nonnegative mass"), "{error}");
    let twice = request(json!([lump.clone(), lump]));
    let error = call_err(&host, METHOD_ANALYSIS_MASS_PROPERTIES, twice);
    assert!(error.contains("exactly one override"), "{error}");
}

const OPEN_SQUARE: &str = "solid open
facet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 10 0 0\nvertex 0 10 0\nendloop\nendfacet
facet normal 0 0 1\nouter loop\nvertex 10 0 0\nvertex 10 10 0\nvertex 0 10 0\nendloop\nendfacet
endsolid open\n";

/// An open surface body has no volume, and once it stopped the assembly in the other one.
#[test]
fn an_assembly_with_an_open_surface_body_goes_into_another_assembly() {
    let mut files = MemoryDocumentFiles::default();
    files.insert("open.stl", OPEN_SQUARE.into()).unwrap();
    let mut ws = Workspace::new(files);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let block = create_block_part(&host, "Block", None);
    let sheet = create_document(&host, "part", "Sheet");
    let import = json!({"path": "open.stl", "format": "stl"});
    call(&host, METHOD_DOCUMENTS_IMPORT, import);
    let sub = create_document(&host, "assembly", "Sub");
    place(&host, sheet, "Sheet:1", at_x(4.0));
    place(&host, block, "Block:1", IDENTITY);
    let top = create_document(&host, "assembly", "Top");
    place(&host, sub, "Sub:1", IDENTITY);
    let mass = rollup(&host, json!({}));
    assert_num(&mass, "massG", 8.0);
    assert_num(&mass, "centroidXMm", 10.0);
    let top = DocumentId::new(top).unwrap();
    let evaluated = ws.evaluate_assembly(top).unwrap();
    let bodies = evaluated.occurrences().iter().map(|row| row.bodies.len());
    assert_eq!(bodies.collect::<Vec<_>>(), [1, 1]);
    assert!((evaluated.total_volume() - 8.0).abs() < 1e-9);
    assert!((evaluated.total_area() - 25.0).abs() < 1e-9);
}

/// The six faces of a block are a closed surface body, and it keeps the volume that it encloses.
#[test]
fn a_closed_surface_body_in_an_assembly_keeps_its_volume() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let skin = create_block_part(&host, "Skin", Some("surface"));
    let top = create_document(&host, "assembly", "Top");
    place(&host, skin, "Skin:1", IDENTITY);
    let evaluated = ws.evaluate_assembly(DocumentId::new(top).unwrap()).unwrap();
    assert!((evaluated.total_volume() - 8.0).abs() < 1e-9);
    assert!((evaluated.total_area() - 24.0).abs() < 1e-9);
}

/// The STL facets of a tetrahedron with sides of 10 mm along the axes from a corner on X.
fn tetrahedron(x: i32) -> String {
    let [o, a, b, c] = [
        format!("{x} 0 0"),
        format!("{} 0 0", x + 10),
        format!("{x} 10 0"),
        format!("{x} 0 10"),
    ];
    let facet = |p: [&String; 3]| {
        let [p, q, r] = p;
        format!(
            "facet normal 0 0 0\nouter loop\nvertex {p}\nvertex {q}\nvertex {r}\nendloop\nendfacet\n"
        )
    };
    [[&o, &b, &a], [&o, &a, &c], [&o, &c, &b], [&a, &b, &c]]
        .map(facet)
        .concat()
}

/// The volume and the area of an assembly that has the facets of one STL file.
fn assembly_with_facets(facets: &str) -> (f64, f64) {
    let mut files = MemoryDocumentFiles::default();
    let text = format!("solid facets\n{facets}endsolid facets\n");
    files.insert("facets.stl", text.into()).unwrap();
    let mut ws = Workspace::new(files);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let part = create_document(&host, "part", "Facets");
    let import = json!({"path": "facets.stl", "format": "stl"});
    call(&host, METHOD_DOCUMENTS_IMPORT, import);
    let top = create_document(&host, "assembly", "Top");
    place(&host, part, "Facets:1", IDENTITY);
    let evaluated = ws.evaluate_assembly(DocumentId::new(top).unwrap()).unwrap();
    (evaluated.total_volume(), evaluated.total_area())
}

/// Two closed facet bodies keep their volumes. With an open square in the same body, the volume
/// integration stops, and the body has an area only.
#[test]
fn facet_bodies_have_a_volume_only_without_open_facets() {
    let area = 1.5 + 3.0_f64.sqrt() / 2.0;
    let square = OPEN_SQUARE
        .replace("solid open\n", "")
        .replace("endsolid open\n", "");
    let square = square
        .replace("vertex 0 ", "vertex 30 ")
        .replace("vertex 10 ", "vertex 40 ");
    for (facets, volumes, expected_area) in [
        (tetrahedron(0) + &tetrahedron(30), 2.0, 2.0 * area),
        (tetrahedron(0) + &square, 0.0, area + 1.0),
    ] {
        let (volume, found) = assembly_with_facets(&facets);
        assert!((volume - volumes / 6.0).abs() < 1e-9, "{volume}");
        assert!((found - expected_area).abs() < 1e-9, "{found}");
    }
}

#[test]
fn shell_thickness_gives_mass_to_surface_bodies_only_when_it_is_set() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_block_part(&host, "Skin", Some("surface"));
    let zero = call(&host, METHOD_ANALYSIS_MASS_PROPERTIES, json!({}));
    assert_num(&zero, "massG", 0.0);

    // Six 4 cm² faces at 0.1 cm give 2.4 cm³; the area stays the modelled area.
    let args = json!({"shellThicknessCm": 0.1, "densityGCm3": 5.0});
    let sheet = call(&host, METHOD_ANALYSIS_MASS_PROPERTIES, args);
    assert_num(&sheet, "massG", 12.0);
    assert_num(&sheet, "surfaceAreaMm2", 2400.0);
    assert_num(&sheet, "centroidXMm", 10.0);
    // A thin cube shell has I = 5·m·s²/18 about its centroid.
    assert_num(&sheet, "inertiaXxGmm2", 100.0 * 5.0 * 12.0 * 4.0 / 18.0);

    let body = json!({"bodyIndex": 0, "shellThicknessCm": 0.1, "densityGCm3": 5.0});
    assert_num(
        &call(&host, METHOD_BODY_PHYSICAL_PROPS, body),
        "massG",
        12.0,
    );
    let error = call_err(&host, METHOD_BODY_PHYSICAL_PROPS, json!({"bodyIndex": 0}));
    assert!(error.contains("shellThicknessCm"), "{error}");
    let negative = json!({"shellThicknessCm": -0.1});
    let error = call_err(&host, METHOD_ANALYSIS_MASS_PROPERTIES, negative);
    assert!(error.contains("-0.1"), "{error}");
}
