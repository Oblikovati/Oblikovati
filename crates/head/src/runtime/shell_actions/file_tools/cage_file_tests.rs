// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::{FreeformCageEdge, FreeformCageFace};

fn square(sharpness: f64) -> FreeformGetCageResult {
    let face = FreeformCageFace {
        vertices: Some(vec![0, 1, 2, 3]),
    };
    FreeformGetCageResult {
        id: 1,
        level: 2,
        vertices: Some(vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 3.0, 1.0],
            [0.0, 3.0, 0.0],
        ]),
        faces: Some(vec![face]),
        creased_edges: Some(vec![FreeformCageEdge {
            a: 0,
            b: 1,
            sharpness,
        }]),
    }
}

#[test]
fn an_obj_file_has_each_cage_with_y_up_and_its_creases() {
    let text = obj_text(&[("Left part".into(), square(0.5)), ("B".into(), square(0.0))]);
    assert!(
        text.contains("o Left_part\n") && text.contains("v 2 1 -3\n"),
        "{text}"
    );
    assert!(
        text.contains("f 1 2 3 4\n") && text.contains("f 5 6 7 8\n"),
        "{text}"
    );
    assert_eq!(text.matches("# crease").count(), 1);
    assert!(text.contains("# crease 1 2 5\n"), "{text}");
}

#[test]
fn a_usd_file_has_the_sharpness_of_each_creased_edge() {
    let text = usd_text(&[("Left part".into(), square(1.0))]);
    assert!(text.starts_with("#usda 1.0\n") && text.contains("def Mesh \"Cage1_Leftpart\""));
    for row in [
        "int[] faceVertexCounts = [4]",
        "int[] creaseIndices = [0, 1]",
        "int[] creaseLengths = [2]",
        "float[] creaseSharpnesses = [10]",
        "(2, 3, 1)",
    ] {
        assert!(text.contains(row), "{row}: {text}");
    }
}
