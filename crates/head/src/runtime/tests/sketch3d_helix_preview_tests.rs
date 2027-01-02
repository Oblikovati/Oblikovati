// SPDX-License-Identifier: GPL-2.0-only
//! The picture and the finished curve of Helical Curve use the clicked axis (#4430).

use super::super::part_panel_picks_tests::runtime_over_box;
use super::start;
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SketchRenderPrimitive;
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
type Path = Vec<[f64; 3]>;

fn open_helix() -> Runtime {
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.HelicalCurve");
    rt
}

fn click(rt: &mut Runtime, at: [f64; 3]) {
    rt.handle_sketch3d_viewport_pick("", at).expect("pick");
}

/// The paths of the new picture; `None` when the picture did not change.
fn new_paths(rt: &mut Runtime) -> Option<Vec<Path>> {
    rt.refresh_helix_preview();
    let update = rt.take_sketch_preview()?;
    let strokes = update.map(|it| {
        it.sample_preview(0.01, &Default::default())
            .expect("strokes")
    });
    let paths = strokes.unwrap_or_default().into_iter();
    let paths = paths.filter_map(|stroke| match stroke {
        SketchRenderPrimitive::Paths3D { paths, .. } => Some(paths.concat()),
        _ => None,
    });
    Some(paths.collect())
}

#[test]
fn the_helix_is_in_the_view_from_the_second_point_until_the_command_ends() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_helix();
    click(&mut rt, [1.0, 0.0, 0.0]);
    assert_eq!(new_paths(&mut rt), None, "one point has no axis");
    click(&mut rt, [3.0, 0.0, 0.0]);
    let shown = new_paths(&mut rt).expect("preview");
    assert_eq!(shown[1], [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]], "axis");
    assert_eq!(new_paths(&mut rt), None, "no change");
    click(&mut rt, [1.0, 0.0, 2.0]);
    let shown = new_paths(&mut rt).expect("preview");
    assert_eq!(shown[0][0], [1.0, 0.0, 0.5], "start side");
    rt.cancel_sketch3d_panel();
    assert_eq!(new_paths(&mut rt), Some(Vec::new()));
}
