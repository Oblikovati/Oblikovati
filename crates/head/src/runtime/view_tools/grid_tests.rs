// SPDX-License-Identifier: GPL-2.0-only
//! The grid of the part view on the live runtime (#4405).
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, frame, runtime_over_box};
use oblikovati_command_core::PanelValue;
use oblikovati_viewport::ViewportGridLines;
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn preset(spacing: f64, subdivisions: i64, extent: f64) -> GridPreset {
    GridPreset {
        spacing,
        subdivisions,
        extent,
        ..GridPreset::default()
    }
}

fn perspective_grid(preset: GridPreset) -> [Vec<Segment>; 2] {
    let camera = CameraState {
        orthographic: false,
        ..CameraState::default()
    };
    let grid = PartGrid {
        plane: ViewportPlaneFrame::xy(),
        preset,
        area: Area::of(&camera, [0.0; 2], preset.extent, 1.5),
    };
    grid.segments()
}

#[test]
fn a_perspective_grid_ends_at_its_extent() {
    let [minor, major] = perspective_grid(preset(100.0, 1, 1000.0));
    assert_eq!(
        (minor.len(), major.len()),
        (0, 22),
        "11 lines for each axis"
    );
    assert!(major.contains(&[[50.0, -50.0], [50.0, 50.0]]));
    let [minor, major] = perspective_grid(preset(100.0, 4, 1000.0));
    assert_eq!((minor.len(), major.len()), (60, 22));
    assert!(minor.contains(&[[-50.0, 2.5], [50.0, 2.5]]));
}

#[test]
fn a_dense_grid_shows_only_each_tenth_line() {
    let [minor, major] = perspective_grid(preset(1.0, 2, 10_000.0));
    assert_eq!((minor.len(), major.len()), (0, 2002));
}

fn orthographic_area(camera: &CameraState) -> Area {
    let [x, y, _] = camera.target;
    Area::of(camera, [x, y], 1000.0, 1.5)
}

#[test]
fn an_orthographic_grid_is_larger_than_the_window_and_stays_for_a_small_pan() {
    let mut camera = CameraState::default();
    let first = orthographic_area(&camera);
    assert!(first.half > camera.frustum_bounds().0 * 1.5 / 2.0);
    camera.target[0] += 0.1;
    assert_eq!(orthographic_area(&camera), first);
    camera.target[0] += 1000.0;
    let [start, end] = orthographic_area(&camera).ends(0);
    assert!(start < camera.target[0] && camera.target[0] < end);
}

#[test]
fn a_wrong_value_is_refused_with_its_limits() {
    let cause = |it: GridPreset| it.valid().unwrap_err();
    assert!(cause(preset(0.0, 1, 10.0)).contains("Grid Spacing 0"));
    assert!(cause(preset(1.0, 101, 10.0)).contains("from 1 to 100"));
    assert!(cause(preset(20.0, 1, 10.0)).contains("the grid spacing 20 or more"));
}

fn major_lines(rt: &mut Runtime) -> Option<usize> {
    let grid: Vec<ViewportGridLines> = rt.take_sketch_grid()?;
    grid.get(1).map(|batch| batch.lines.len())
}

#[test]
fn the_part_view_has_a_grid_after_ok_and_in_the_next_session() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let options = Some(folder.path().join("options.yaml"));
    let open = || {
        let rt = runtime_over_box();
        rt.with_prompt_prefs_path(options.clone()).unwrap()
    };
    let mut rt = open();
    assert!(rt.part_grid().is_none(), "no grid before the first preset");
    rt.start_command("View.GridPreset").unwrap();
    frame(&mut rt);
    change(&mut rt, SPACING, PanelValue::Text("5".into()));
    assert!(rt.commit_view_form(false));
    assert!(major_lines(&mut rt).is_some_and(|count| count > 0));
    assert!(rt.take_sketch_grid().is_none(), "nothing changed");
    drop(rt);
    assert_eq!(open().part_grid().unwrap().preset.spacing, 5.0);
}

#[test]
fn a_preset_for_the_current_window_does_not_change_the_others() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let camera = rt.workspace.camera().clone();
    let other = rt.front_window_id().unwrap() + 1;
    let set = |rt: &mut Runtime, windows: &str, spacing: &str| {
        rt.start_command("View.GridPreset").unwrap();
        frame(rt);
        change(rt, WINDOWS, PanelValue::Choice(windows.into()));
        change(rt, SPACING, PanelValue::Text(spacing.into()));
        assert!(rt.commit_view_form(false));
        let others = rt.part_grid_for(other, &camera).unwrap();
        [rt.part_grid().unwrap(), others].map(|grid| grid.preset.spacing)
    };
    assert_eq!(set(&mut rt, "All", "20"), [20.0; 2]);
    assert_eq!(set(&mut rt, "Current", "5"), [5.0, 20.0]);
    assert_eq!(set(&mut rt, "All", "50"), [50.0; 2]);
}

#[test]
fn the_options_of_an_older_version_have_the_corner_grid() {
    let text = "{\"spacing\": 5.0, \"subdivisions\": 2, \"extent\": 10.0}";
    let read: GridPreset = serde_json::from_str(text).unwrap();
    assert!(read.corner && !read.labels);
}
