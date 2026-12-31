// SPDX-License-Identifier: GPL-2.0-only
//! The planar strokes and the block strokes that a document gives to a viewport (#4308).

use super::display::sample_display_batch;
use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch,
    SketchRenderPrimitive as Stroke, ViewportSketchBlock, ViewportSketchDisplay,
    ViewportSketchSelection, WrappedCylinderFrame,
};
use crate::document_sketch::{
    DocumentSketchId, DocumentSketches, SketchBlockInstance, SketchGeometryProjection,
    SketchLineStyle as Style, SketchProjectionSource,
};
use crate::sketch::{Sketch2D, SketchEntityId as Id, SketchPlane};
use crate::tests::shape_fixture::no_parameters;
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, Rgba};
use std::collections::BTreeSet;
use std::f64::consts::FRAC_PI_2;

const SKETCH: DocumentSketchId = DocumentSketchId(500);
const BLOCK: Id = Id(40);

fn gray(level: f32) -> Rgba {
    Rgba {
        r: level,
        g: level,
        b: level,
        a: 1.0,
    }
}

fn palette() -> SketchOverlayPalette {
    SketchOverlayPalette {
        geometry: gray(0.1),
        selected: gray(0.9),
        projected: gray(0.5),
        ..Default::default()
    }
}

fn color(r: u8) -> Color {
    let source = OVERRIDE_COLOR_SOURCE;
    Color {
        r,
        g: 0,
        b: 0,
        opacity: 1.0,
        source,
    }
}

/// One line from `from` to `to` with the identities `first`, `first + 1`, and `first + 2`.
fn line(first: u64, from: [f64; 2], to: [f64; 2]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    sketch.add_defining_point(Id(first), from).expect("point");
    sketch.add_defining_point(Id(first + 1), to).expect("point");
    let ends = [Id(first), Id(first + 1)];
    sketch.add_line(Id(first + 2), ends).expect("line");
    sketch
}

fn document() -> DocumentSketches {
    let mut sketches = DocumentSketches::default();
    let geometry = line(1, [0., 0.], [5., 0.]);
    let added = sketches.add(SKETCH, "Sketch1", SketchPlane::xy(), geometry);
    added.expect("sketch");
    let rib = line(1, [0., 0.], [1., 0.]);
    sketches.define_block_geometry("Rib", rib).expect("block");
    let turned = SketchBlockInstance::new(BLOCK, "Rib", [3., 4.], FRAC_PI_2, 2.);
    let placed = sketches.insert_block_instance(SKETCH, turned.expect("instance"));
    placed.expect("placed block");
    sketches
}

fn sample(
    sketches: &DocumentSketches,
    cylinder: Option<WrappedCylinderFrame>,
) -> SketchRenderBatch {
    let frame = |_: &_| Ok((SketchPlane::xy(), Vec::new(), cylinder));
    let sampler = sketches.overlay_sampler(
        &no_parameters(),
        "Part1.opd",
        (&BTreeSet::new(), Default::default()),
        frame,
    );
    sampler.sample(0.01, &palette()).expect("strokes")
}

/// Color, width, line style, and chords of the only curve of `entity`.
fn curve(batch: &SketchRenderBatch, entity: Id) -> (Rgba, f64, SketchLineStyle, Vec<[f64; 2]>) {
    let mut found = batch.items.iter().filter_map(|item| match &item.primitive {
        Stroke::Paths2D {
            paths,
            color,
            line_style,
            width,
            ..
        } if item.entity_key == Some((SKETCH.0, entity.0)) => {
            Some((color.clone(), *width, *line_style, paths[0].clone()))
        }
        _ => None,
    });
    let first = found.next().expect("a curve");
    assert!(found.next().is_none(), "one curve for {entity:?}");
    first
}

fn assert_path(path: &[[f64; 2]], expected: &[[f64; 2]]) {
    assert_eq!(path.len(), expected.len());
    for (a, b) in path.iter().zip(expected) {
        assert!(
            (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9,
            "{path:?}, expected {expected:?}"
        );
    }
}

#[test]
fn a_block_is_drawn_where_its_instance_is() {
    let batch = sample(&document(), None);
    assert_eq!(batch.declines, []);
    assert_path(&curve(&batch, Id(3)).3, &[[0., 0.], [5., 0.]]);
    let (shown, _, style, path) = curve(&batch, BLOCK);
    assert_path(&path, &[[3., 4.], [3., 6.]]);
    assert_eq!((shown, style), (gray(0.1), SketchLineStyle::Solid));
    let cross = batch.items.iter().any(|item| {
        matches!(&item.primitive, Stroke::Point2D { position, style: SketchPointStyle::Cross, .. }
            if *position == [3., 4.] && item.entity_key == Some((SKETCH.0, BLOCK.0)))
    });
    assert!(cross, "a mark at the insertion point");
}

#[test]
fn the_instance_color_wins_over_the_definition_color() {
    let mut sketches = document();
    let dashed = Some("Dashed".to_owned());
    sketches
        .set_block_definition_style("Rib", Some(color(255)), dashed, Some(2.0), None)
        .expect("definition style");
    let (shown, width, style, _) = curve(&sample(&sketches, None), BLOCK);
    assert_eq!((shown.r, shown.g, width), (1.0, 0.0, 5.0));
    assert_eq!(style, SketchLineStyle::Dash);
    sketches
        .set_block_instance_color(SKETCH, BLOCK, Some(color(51)))
        .expect("instance color");
    let (shown, ..) = curve(&sample(&sketches, None), BLOCK);
    assert!((shown.r - 0.2).abs() < 1e-6, "{shown:?}");
}

#[test]
fn the_line_color_of_the_sketch_colors_its_curves() {
    let mut sketches = document();
    let red = Style {
        color: Some([255, 0, 0]),
        ..Default::default()
    };
    sketches.set_line_style(SKETCH, red).expect("style");
    let (shown, ..) = curve(&sample(&sketches, None), Id(3));
    assert_eq!((shown.r, shown.g, shown.a), (1.0, 0.0, 1.0));
}

/// Show Format was only for the API: the picture showed the formats in each state (#4430).
#[test]
fn hidden_formats_give_a_curve_the_default_look() {
    let mut sketches = document();
    let (plain, width, style, _) = curve(&sample(&sketches, None), Id(3));
    let format = oblikovati_api::types::SketchEntityFormat {
        line_type: oblikovati_api::types::SKETCH_LINE_DASHED,
        override_color: color(255),
        line_weight: 2.0,
    };
    sketches
        .set_entity_format(SKETCH, Id(3), format)
        .expect("format");
    let (shown, _, dashed, _) = curve(&sample(&sketches, None), Id(3));
    assert_eq!((shown.r, dashed), (1.0, SketchLineStyle::Dash));
    sketches.set_show_format(false);
    let (hidden, hidden_width, hidden_style, _) = curve(&sample(&sketches, None), Id(3));
    assert_eq!((hidden, hidden_width, hidden_style), (plain, width, style));
}

/// A projection is fully constrained too; the earlier picture showed only that (#4430).
#[test]
fn a_projected_curve_has_the_projected_color_until_its_link_is_broken() {
    let palette = palette();
    let mut sketches = document();
    let (plain, ..) = curve(&sample(&sketches, None), Id(3));
    assert_eq!(plain, palette.geometry);
    let link = SketchGeometryProjection {
        entity: Id(3),
        points: vec![Id(1), Id(2)],
        ground_constraint: None,
        source: SketchProjectionSource::OriginCenterPoint,
    };
    sketches
        .set_geometry_projections(SKETCH, vec![link])
        .expect("link");
    let (linked, ..) = curve(&sample(&sketches, None), Id(3));
    assert_eq!(linked, palette.projected);
    sketches
        .break_geometry_projection_link(SKETCH, Id(3))
        .expect("break the link");
    let (free, ..) = curve(&sample(&sketches, None), Id(3));
    assert_eq!(free, palette.geometry);
}

#[test]
fn a_sketch_without_a_frame_is_told_and_a_hidden_sketch_is_not_drawn() {
    let mut sketches = document();
    let lost = sketches.overlay_sampler(
        &no_parameters(),
        "",
        (&BTreeSet::new(), Default::default()),
        |_| Err("no face".into()),
    );
    let batch = lost.sample(0.01, &palette()).expect("batch");
    assert!(batch.items.is_empty());
    let [decline] = batch.declines.as_slice() else {
        panic!("{:?}: expected one cause", batch.declines)
    };
    assert_eq!(
        (decline.sketch, decline.entity, decline.cause.as_str()),
        (500, 0, "no face")
    );
    sketches.set_visible(SKETCH, false).expect("hide");
    assert_eq!(sample(&sketches, None), SketchRenderBatch::default());
}

#[test]
fn a_wrapped_sketch_bends_around_its_cylinder() {
    let cylinder = WrappedCylinderFrame {
        origin: [0.; 3],
        axis: [0., 0., 1.],
        radial: [1., 0., 0.],
        radius: 2.,
        seam_angle: 0.,
        v_bounds: [0., 9.],
        outward_normal_forward: true,
    };
    let batch = sample(&document(), Some(cylinder));
    let paths: Vec<_> = batch
        .items
        .iter()
        .filter_map(|item| match &item.primitive {
            Stroke::Paths3D { paths, .. } => Some((item.entity_key, paths[0].clone())),
            _ => None,
        })
        .collect();
    let line = &paths
        .iter()
        .find(|path| path.0 == Some((500, 3)))
        .expect("line")
        .1;
    // 5 cm on a radius of 2 cm are 2.5 rad, and one chord turns 0.05 rad at most.
    assert_eq!(line.len(), 51);
    for at in line {
        // The stroke is a little outside the face, thus the face does not hide it.
        assert!(
            (at[0].hypot(at[1]) - 2.002).abs() < 1e-9 && at[2] == 0.0,
            "{at:?}"
        );
    }
    let last = line[50];
    assert!((last[1].atan2(last[0]) - 2.5).abs() < 1e-9, "{last:?}");
    let block = &paths
        .iter()
        .find(|path| path.0 == Some((500, 40)))
        .expect("block")
        .1;
    assert!((block[1][2] - 6.0).abs() < 1e-9, "{block:?}");
}

fn display_with_block(scale: f64) -> ViewportSketchDisplay {
    let instance = SketchBlockInstance::new(BLOCK, "Rib", [0., 0.], 0., scale).expect("instance");
    let block = ViewportSketchBlock {
        instance,
        geometry: line(1, [0., 0.], [2., 0.]),
        text_declines: Vec::new(),
        definition_color: None,
        definition_line_type: None,
        definition_line_weight: None,
    };
    ViewportSketchDisplay {
        working_scale: 1.,
        sketch: SKETCH,
        plane: SketchPlane::xy(),
        geometry: Sketch2D::default(),
        text_declines: Vec::new(),
        blocks: vec![block],
        line_color: None,
        curvature: Vec::new(),
        entity_states: Default::default(),
        wrapped_cylinder: None,
        line_types: Vec::new(),
    }
}

#[test]
fn a_selected_block_has_the_selection_color() {
    let selection = ViewportSketchSelection {
        entities: vec![(SKETCH, BLOCK)],
        ..Default::default()
    };
    let batch = sample_display_batch(&[display_with_block(1.)], 0.01, &palette(), &selection);
    let batch = batch.expect("strokes");
    assert_eq!(curve(&batch, BLOCK).0, gray(0.9));
    assert!(batch.items.iter().all(|item| match &item.primitive {
        Stroke::Point2D { color, .. } => *color == gray(0.9),
        _ => true,
    }));
}

#[test]
fn a_block_that_leaves_the_number_range_is_told() {
    let nothing = ViewportSketchSelection::default();
    let batch = sample_display_batch(&[display_with_block(f64::MAX)], 0.01, &palette(), &nothing);
    let declines = batch.expect("strokes").declines;
    assert!(!declines.is_empty());
    for decline in declines {
        assert_eq!((decline.sketch, decline.entity), (500, 40));
        assert!(!decline.cause.is_empty());
    }
}
