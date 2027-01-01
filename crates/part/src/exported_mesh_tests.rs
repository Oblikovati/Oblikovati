// SPDX-License-Identifier: GPL-2.0-only
use super::ExportedMesh;

/// The corners and the outward triangles of a box.
const BOX: [[usize; 3]; 12] = [
    [0, 2, 1],
    [0, 3, 2],
    [4, 5, 6],
    [4, 6, 7],
    [0, 1, 5],
    [0, 5, 4],
    [1, 2, 6],
    [1, 6, 5],
    [2, 3, 7],
    [2, 7, 6],
    [3, 0, 4],
    [3, 4, 7],
];

fn box_stl(triangles: &[[usize; 3]], height: f32, low: f32, high: f32) -> Vec<u8> {
    let corner = |index: usize| {
        let x = if [1, 2].contains(&(index % 4)) {
            high
        } else {
            low
        };
        let y = if index % 4 > 1 { high } else { low };
        [x, y, if index > 3 { height } else { 0.0 }]
    };
    let mut bytes = Vec::new();
    for triangle in triangles {
        bytes.extend([0; 12]);
        let corners = triangle.iter().flat_map(|index| corner(*index));
        bytes.extend(corners.flat_map(f32::to_le_bytes));
        bytes.extend([0; 2]);
    }
    bytes
}

fn mesh_of(parts: &[Vec<u8>]) -> ExportedMesh {
    let bytes = [vec![0; 84], parts.concat()].concat();
    ExportedMesh::from_binary_stl(&bytes).unwrap()
}

/// Positive when the contour runs to the left.
fn area(contour: &[[f64; 2]]) -> f64 {
    let next = contour.iter().cycle().skip(1);
    let twice = contour
        .iter()
        .zip(next)
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0]);
    twice.sum::<f64>() / 2.0
}

#[test]
fn a_box_is_closed_and_a_box_without_a_triangle_is_open() {
    assert_eq!(
        mesh_of(&[box_stl(&BOX, 10.0, 0.0, 10.0)]).open_edge_count(),
        0
    );
    let open = mesh_of(&[box_stl(&BOX[1..], 10.0, 0.0, 10.0)]);
    assert_eq!(open.open_edge_count(), 3);
    assert!(open.slices(1.0).unwrap_err().contains("closed shell"));
}

#[test]
fn surfaces_within_the_stitch_distance_are_one_shell() {
    let bottom = box_stl(&BOX[..2], 10.0, 0.004, 10.004);
    let rest = box_stl(&BOX[2..], 10.0, 0.0, 10.0);
    assert_eq!(mesh_of(&[bottom, rest.clone()]).open_edge_count(), 0);
    let away = box_stl(&BOX[..2], 10.0, 0.5, 10.5);
    assert_eq!(mesh_of(&[away, rest]).open_edge_count(), 8);
}

#[test]
fn the_slices_are_in_the_middle_of_the_layers() {
    let mesh = mesh_of(&[box_stl(&BOX, 10.0, 0.0, 10.0)]);
    let slices = mesh.slices(0.5).unwrap();
    assert_eq!(slices.len(), 20);
    assert_eq!((slices[0].height_mm, slices[19].height_mm), (0.25, 9.75));
    assert!(slices.iter().all(|slice| slice.contours.len() == 1));
    assert!((area(&slices[7].contours[0]) - 100.0).abs() < 1e-9);
    // The last 1.0 mm is less than half a layer of 3 mm, and 2.5 mm is more than half of 4 mm.
    assert_eq!(mesh.slices(3.0).unwrap().len(), 3);
    assert_eq!(mesh.slices(3.9).unwrap().len(), 3);
}

#[test]
fn a_hole_runs_the_other_way_and_inside_out_triangles_are_turned() {
    let outer = box_stl(&BOX, 10.0, 0.0, 10.0);
    let hole = BOX.map(|[a, b, c]| [a, c, b]);
    let mesh = mesh_of(&[outer, box_stl(&hole, 10.0, 2.0, 4.0)]);
    let mut areas: Vec<f64> = mesh.slices(5.0).unwrap()[0]
        .contours
        .iter()
        .map(|it| area(it))
        .collect();
    areas.sort_by(f64::total_cmp);
    assert!(
        (areas[0] + 4.0).abs() < 1e-9 && (areas[1] - 100.0).abs() < 1e-9,
        "{areas:?}"
    );
    let turned = mesh_of(&[box_stl(&hole, 10.0, 0.0, 10.0)]);
    assert!(area(&turned.slices(5.0).unwrap()[0].contours[0]) > 0.0);
}

#[test]
fn the_contour_file_has_each_slice_and_the_end_mark() {
    let mesh = mesh_of(&[box_stl(&BOX, 10.0, 0.0, 10.0)]);
    let (bytes, count) = mesh.contour_file(0.5).unwrap();
    assert_eq!(count, 20);
    assert!(bytes.starts_with(b"-SLCVER 2.0 -UNIT MM -TYPE PART"));
    let header = bytes.iter().position(|byte| *byte == 0x1a).unwrap() + 1;
    let first = header + 256 + 1 + 16;
    let height = f32::from_le_bytes(bytes[first..first + 4].try_into().unwrap());
    assert_eq!(height, 0.25);
    assert!(bytes.ends_with(&[0xff; 4]));
    assert!(mesh.contour_file(25.0).unwrap_err().contains("thickness"));
}

#[test]
fn a_damaged_file_is_refused() {
    for length in [0, 84, 100] {
        assert!(
            ExportedMesh::from_binary_stl(&vec![0; length]).is_err(),
            "{length}"
        );
    }
}
