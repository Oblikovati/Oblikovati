// SPDX-License-Identifier: GPL-2.0-only
//! Shared UI lookup and coordinate helpers for native application BDD step modules.
use super::diagnostics;
use crate::native::quick_access_icons;

pub(crate) fn window_geometry(title: &str) -> Option<([f32; 2], [f32; 2])> {
    diagnostics::window_geometry(title)
}

/// Read GUI window bounds; example: `window_occlusions()` before a viewport pixel check.
pub(crate) fn window_occlusions() -> Vec<[f32; 4]> {
    diagnostics::window_occlusions()
}

pub(crate) fn pointer_pixels(position: [f32; 2]) -> [i32; 2] {
    diagnostics::pointer_pixels(position)
}

/// Locate a visible Quick Access icon; example: `toolbar_icon_center("Parameters")`.
pub(crate) fn toolbar_icon_center(label: &str) -> [i32; 2] {
    let center = quick_access_icons::standard_icon_center(label)
        .unwrap_or_else(|| panic!("toolbar icon {label:?}: expected a visible command"));
    diagnostics::pointer_pixels(center)
}

pub(crate) fn rendered_label_center(label: &str) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let wanted: String = label.chars().filter(|ch| !ch.is_whitespace()).collect();
    let run = frame
        .runs
        .iter()
        .filter(|run| {
            run.text
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .eq(wanted.chars())
        })
        .min_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]))
        .map(|run| run.center())
        .or_else(|| quick_access_icons::standard_icon_center(label))
        .unwrap_or_else(|| {
            panic!(
                "label {label:?}: expected visible control in {:?}",
                frame.runs
            )
        });
    diagnostics::pointer_pixels(run)
}

fn tab_label_run<'a>(
    frame: &'a diagnostics::RenderedFrame,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let (position, size) =
        diagnostics::window_geometry("##open-document-tabs").expect("document tab strip");
    frame
        .runs
        .iter()
        .find(|run| {
            run.text.starts_with(label)
                && (0..2).all(|axis| {
                    run.center()[axis] >= position[axis]
                        && run.center()[axis] < position[axis] + size[axis]
                })
        })
        .unwrap_or_else(|| panic!("tab {label:?}: expected a label in the tab strip"))
}

pub(crate) fn tab_label_center(label: &str) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    diagnostics::pointer_pixels(tab_label_run(&frame, label).center())
}

pub(crate) fn tab_close_mark(label: &str) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let run = tab_label_run(&frame, label);
    let marks: Vec<_> = frame
        .marks
        .iter()
        .filter(|mark| {
            mark.list == run.list
                && mark.position[0] > run.maximum[0]
                && mark.position[0] < run.maximum[0] + 30.
                && mark.position[1] >= run.minimum[1] - 2.
                && mark.position[1] <= run.maximum[1] + 2.
        })
        .collect();
    assert!(
        !marks.is_empty(),
        "tab {label:?}: expected its visible close mark"
    );
    let point = std::array::from_fn(|axis| {
        marks.iter().map(|mark| mark.position[axis]).sum::<f32>() / marks.len() as f32
    });
    diagnostics::pointer_pixels(point)
}

pub(crate) fn rendered_label_in_rect(label: &str, min: [f32; 2], max: [f32; 2]) -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let run = frame
        .runs
        .iter()
        .find(|run| {
            run.text == label
                && (0..2)
                    .all(|axis| run.center()[axis] >= min[axis] && run.center()[axis] < max[axis])
        })
        .unwrap_or_else(|| {
            panic!(
                "label {label:?}: expected in rectangle {min:?}..{max:?}; found {:?}",
                frame.runs
            )
        });
    diagnostics::pointer_pixels(run.center())
}

pub(crate) fn rendered_label_start(label: &str) -> [i32; 2] {
    let wanted: String = label.chars().filter(|ch| !ch.is_whitespace()).collect();
    let frame = diagnostics::rendered_frame();
    let run = frame
        .runs
        .iter()
        .find(|run| {
            run.text
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .collect::<String>()
                .starts_with(&wanted)
        })
        .unwrap_or_else(|| {
            panic!(
                "label {label:?}: expected visible control in {:?}",
                frame.runs
            )
        });
    diagnostics::pointer_pixels([run.minimum[0] + 5., run.center()[1]])
}

pub(crate) fn rendered_sketch_row_center() -> [i32; 2] {
    let frame = diagnostics::rendered_frame();
    let rows: Vec<_> = frame
        .runs
        .iter()
        .filter(|run| run.text.contains("[DOF"))
        .collect();
    let [row] = rows.as_slice() else {
        panic!("sketch rows {rows:?}: expected exactly one visible sketch")
    };
    diagnostics::pointer_pixels(row.center())
}
