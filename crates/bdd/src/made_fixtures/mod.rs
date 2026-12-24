// SPDX-License-Identifier: GPL-2.0-only
//! Input files that the MCAD-Scenarios snapshot does not have, made from their description (#4402).
//!
//! The snapshot kept only native documents. Its `FIXTURES.md` files describe the other inputs
//! with sizes, coordinates, and names, thus the harness can make the same content. A file
//! without such a description is not made here: `missing_fixtures` reports it.

mod pictures;
mod tables;

use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

type Contents = fn() -> Vec<u8>;

const MADE: &[(&str, Contents)] = &[
    (
        "features/application/appearance-editor/fixtures/checker-blue-gold.png",
        pictures::blue_and_gold_checker,
    ),
    ("fixtures/cad/import/tetrahedron.stl", || tetrahedron(10)),
    ("fixtures/cad/import/tetrahedron-20.stl", || tetrahedron(20)),
    (
        "fixtures/cad/points-import/three-points.xlsx",
        tables::three_points_workbook,
    ),
    (
        "fixtures/cad/sketch-image/checkerboard.bmp",
        pictures::checkerboard,
    ),
    ("fixtures/cad/sketch-image/i.bmp", pictures::color_reference),
    (
        "fixtures/cad/sketch-image/i-updated.bmp",
        pictures::changed_color_reference,
    ),
    ("fixtures/cad/sketch-image/z.bmp", pictures::malformed),
    (
        "fixtures/cad/geometry-format/scenario-lines.lin",
        tables::border_and_center,
    ),
    (
        "fixtures/cad/geometry-format/inventory-candidate.lin",
        tables::line_type_inventory,
    ),
    (
        "fixtures/cad/geometry-format/browser-environment/acadiso.lin",
        tables::border_and_center,
    ),
    (
        "fixtures/cad/geometry-format/browser-environment/scenario-lines.lin",
        tables::border_and_center,
    ),
    (
        "fixtures/preferences/ribbon-normal/ribbon-customization.xml",
        normal_ribbon,
    ),
];

/// The path of the made file or folder; `None` when the harness does not make it.
pub(crate) fn find(relative: &str) -> Result<Option<PathBuf>, String> {
    static ROOT: OnceLock<Result<tempfile::TempDir, String>> = OnceLock::new();
    let root = ROOT.get_or_init(make_all).as_ref().map_err(Clone::clone)?;
    Ok(Some(root.path().join(relative)).filter(|path| path.exists()))
}

fn make_all() -> Result<tempfile::TempDir, String> {
    let root = tempfile::Builder::new()
        .prefix("oblikovati-bdd-made-")
        .tempdir()
        .map_err(|cause| format!("folder for the made fixtures: {cause}"))?;
    for (relative, contents) in MADE {
        write_new(&root.path().join(relative), &contents())?;
    }
    Ok(root)
}

fn write_new(path: &Path, contents: &[u8]) -> Result<(), String> {
    let folder = path.parent().unwrap_or(path);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(path, contents))
        .map_err(|cause| format!("write the made fixture {}: {cause}", path.display()))
}

/// Four faces, with a corner at the origin and one at `size` on each axis.
fn tetrahedron(size: u32) -> Vec<u8> {
    let corners = [[0, 0, 0], [size, 0, 0], [0, size, 0], [0, 0, size]];
    let faces = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let mut text = String::from("solid tetrahedron\n");
    for face in faces {
        text.push_str("  facet normal 0 0 0\n    outer loop\n");
        for [x, y, z] in face.map(|index: usize| corners[index]) {
            text.push_str(&format!("      vertex {x} {y} {z}\n"));
        }
        text.push_str("    endloop\n  endfacet\n");
    }
    text.push_str("endsolid tetrahedron\n");
    text.into_bytes()
}

/// The README of the profile specifies version 5, the normal appearance, and no custom command.
fn normal_ribbon() -> Vec<u8> {
    b"<ribbon-customization version=\"5\" appearance=\"normal\"/>\n".to_vec()
}
