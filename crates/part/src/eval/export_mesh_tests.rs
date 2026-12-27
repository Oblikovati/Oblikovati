// SPDX-License-Identifier: GPL-2.0-only
//! OBJ, PLY, 3MF, and glTF 2.0 files read back with the volume of the model in millimetres (#4392).
use super::{EvaluatedPart, request, two_blocks};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkde3mf::rw_3mf::Rw3mfCafReader;
use martensite_tkdegltf::rw_gltf::RwGltfCafReader;
use martensite_tkernel::{message::ProgressRange, tcollection::AsciiString};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkmath::poly::mesh_purpose;
use martensite_tkrwmesh::rw_mesh::{RwMeshCafReader as _, RwMeshCoordinateSystem};
use serde_json::Value;

type Triangle = [[f64; 3]; 3];
type Reader = fn(&[u8]) -> Vec<Triangle>;

/// The signed volume of the triangles: it is positive only when each face points outward.
fn volume(triangles: &[Triangle]) -> f64 {
    let volumes = triangles.iter().map(|[a, b, c]| {
        let cross = |i: usize, j: usize| b[i] * c[j] - b[j] * c[i];
        (a[0] * cross(1, 2) + a[1] * cross(2, 0) + a[2] * cross(0, 1)) / 6.0
    });
    volumes.sum()
}

fn numbers<T: std::str::FromStr>(line: &str) -> Vec<T> {
    line.split_whitespace()
        .filter_map(|word| word.parse().ok())
        .collect()
}

fn corners(points: &[Vec<f64>], indices: [usize; 3]) -> Triangle {
    indices.map(|index| [points[index][0], points[index][1], points[index][2]])
}

fn obj_triangles(bytes: &[u8]) -> Vec<Triangle> {
    let text = std::str::from_utf8(bytes).unwrap();
    let tagged = |tag: &'static str| text.lines().filter_map(move |line| line.strip_prefix(tag));
    let points: Vec<Vec<f64>> = tagged("v ").map(numbers).collect();
    let index = |word: &str| word.split('/').next().unwrap().parse::<usize>().unwrap() - 1;
    let faces = tagged("f ").map(|line| {
        let face: Vec<usize> = line.split_whitespace().map(index).collect();
        corners(&points, face.try_into().expect("three corners"))
    });
    faces.collect()
}

fn ply_triangles(bytes: &[u8]) -> Vec<Triangle> {
    let text = std::str::from_utf8(bytes).unwrap();
    let count = |element: &str| -> usize {
        let mut lines = text.lines().filter_map(|line| line.strip_prefix(element));
        lines.next().expect(element).trim().parse().unwrap()
    };
    let (nodes, faces) = (count("element vertex "), count("element face "));
    let (_, body) = text.split_once("end_header\n").unwrap();
    let points: Vec<Vec<f64>> = body.lines().take(nodes).map(numbers).collect();
    let rows = body.lines().skip(nodes).take(faces);
    rows.map(|line| {
        let row: Vec<usize> = numbers(line);
        assert_eq!(row[0], 3, "{line}");
        corners(&points, [row[1], row[2], row[3]])
    })
    .collect()
}

fn shape_triangles(shape: &Shape) -> Vec<Triangle> {
    let mut faces = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    let mut triangles = Vec::new();
    while faces.more() {
        let face = topods::face(faces.current()).unwrap();
        let (mesh, location) = BRepTool::triangulation(&face, mesh_purpose::NONE).unwrap();
        let mesh = mesh.get().expect("a face with triangles");
        let is_reversed = face.orientation() == Orientation::Reversed;
        for index in 1..=mesh.nb_triangles() {
            let (a, b, c) = mesh.triangle(index).unwrap().get();
            let corner = |node| {
                let point = mesh
                    .node(node)
                    .unwrap()
                    .transformed(location.transformation());
                [point.x(), point.y(), point.z()]
            };
            let (b, c) = if is_reversed { (c, b) } else { (b, c) };
            triangles.push([corner(a), corner(b), corner(c)]);
        }
        faces.next().unwrap();
    }
    triangles
}

fn three_mf_triangles(bytes: &[u8]) -> Vec<Triangle> {
    let mut reader = Rw3mfCafReader::new();
    let mut stream = std::io::Cursor::new(bytes.to_vec());
    let name = AsciiString::from("model.3mf");
    let read = reader.perform_stream(&mut stream, &ProgressRange::default(), &name);
    assert!(read.unwrap());
    shape_triangles(&reader.single_shape().unwrap())
}

fn gltf_triangles(bytes: &[u8]) -> Vec<Triangle> {
    let mut reader = RwGltfCafReader::new();
    reader.set_system_length_unit(0.001);
    reader.set_system_coordinate_system_kind(RwMeshCoordinateSystem::Z_UP);
    let mut stream = std::io::Cursor::new(bytes.to_vec());
    let name = AsciiString::from("model.gltf");
    let read = reader.perform_stream(&mut stream, &ProgressRange::default(), &name);
    assert!(read.unwrap());
    shape_triangles(&reader.single_shape().unwrap())
}

#[test]
fn mesh_files_enclose_the_exact_millimetre_volume() {
    let (part, keys) = two_blocks();
    let readers: [(&str, Reader); 5] = [
        ("obj", obj_triangles),
        ("ply", ply_triangles),
        ("3mf", three_mf_triangles),
        ("gltf", gltf_triangles),
        ("glb", gltf_triangles),
    ];
    for (format, read) in readers {
        for (keys, count, expected) in [(&keys[..0], 24, 9000.0), (&keys[1..], 12, 1000.0)] {
            let file = part.export_bodies(&request(format, &[], keys), "Export");
            let (bytes, reply) = file.unwrap();
            let triangles = read(&bytes);
            assert_eq!(reply.triangle_count, count, "{format}");
            assert_eq!(triangles.len() as i64, count, "{format}");
            let found = volume(&triangles);
            assert!((found - expected).abs() < 1e-2, "{format}: {found}");
        }
    }
}

/// The part has x from 0 to 6 cm. The second occurrence is a mirror image at x from 14 to 20 cm.
#[test]
fn mesh_files_have_each_component_at_its_place() {
    let (part, _) = two_blocks();
    let paths = [
        vec!["Pair:1".into(), "Export:1".into()],
        vec!["Export:2".to_owned()],
    ];
    let mut poses = [super::IDENTITY; 2];
    poses[1][0] = -1.0;
    poses[1][3] = 20.0;
    let placed = [0, 1].map(|index| (paths[index].as_slice(), &poses[index], &part));
    let readers: [(&str, Reader); 5] = [
        ("obj", obj_triangles),
        ("ply", ply_triangles),
        ("3mf", three_mf_triangles),
        ("gltf", gltf_triangles),
        ("glb", gltf_triangles),
    ];
    for (format, read) in readers {
        let file = EvaluatedPart::export_placed(&placed, &request(format, &[], &[]), "Pairs");
        let (bytes, reply) = file.unwrap();
        assert_eq!(
            (reply.triangle_count, reply.warnings),
            (48, None),
            "{format}"
        );
        let triangles = read(&bytes);
        let found = volume(&triangles);
        assert!((found - 18000.0).abs() < 1e-1, "{format}: {found}");
        let across: Vec<f64> = triangles.iter().flatten().map(|corner| corner[0]).collect();
        let largest = across.iter().copied().fold(0.0, f64::max);
        assert!((largest - 200.0).abs() < 1e-3, "{format}: {largest}");
        let is_gap_free = across.iter().any(|x| (61.0..139.0).contains(x));
        assert!(!is_gap_free, "{format}: a component is not at its place");
    }
}

#[test]
fn gltf_writes_meters_y_up_and_preserves_assembly_names() {
    let (part, keys) = two_blocks();
    let (part_bytes, _) = part
        .export_bodies(&request("gltf", &[], &keys[..1]), "Cube")
        .unwrap();
    let doc: Value = serde_json::from_slice(&part_bytes).unwrap();
    assert_eq!(doc["asset"]["version"], "2.0");
    let min = doc["accessors"][0]["min"].as_array().unwrap();
    let max = doc["accessors"][0]["max"].as_array().unwrap();
    // 2 cm = 0.02 m; Z-up [0..0.02, 0..0.02, 0..0.02] becomes Y-up [0..0.02, 0..0.02, -0.02..0].
    assert!((min[2].as_f64().unwrap() + 0.02).abs() < 1e-6);
    assert!((max[0].as_f64().unwrap() - 0.02).abs() < 1e-6);
    assert!((max[1].as_f64().unwrap() - 0.02).abs() < 1e-6);

    let paths = [
        vec!["Pair:1".into(), "Export:1".into()],
        vec!["Export:2".to_owned()],
    ];
    let mut poses = [super::IDENTITY; 2];
    poses[1][3] = 20.0;
    let placed = [0, 1].map(|index| (paths[index].as_slice(), &poses[index], &part));
    let (asm_bytes, _) =
        EvaluatedPart::export_placed(&placed, &request("gltf", &[], &[]), "Pairs").unwrap();
    let asm: Value = serde_json::from_slice(&asm_bytes).unwrap();
    let node_names: Vec<&str> = asm["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["name"].as_str())
        .collect();
    for expected in ["Pairs", "Pair:1", "Export:1", "Export:2"] {
        assert!(node_names.contains(&expected), "{node_names:?}");
    }
    let (glb_bytes, _) =
        EvaluatedPart::export_placed(&placed, &request("glb", &[], &[]), "Pairs").unwrap();
    assert!(glb_bytes.starts_with(b"glTF"));
}
