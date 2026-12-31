// SPDX-License-Identifier: GPL-2.0-only
//! The user selects a picture, places it, and changes it in the window (#4430).

use crate::runtime::tests::sketch_tool_input_tests::{Runtime, click, frame, hover, open_sketch};
use oblikovati_gui::{
    GuiBrowserImage, GuiImageTurn, GuiShellAction, GuiSketchImageAction as Ask,
    GuiSketchImageWindow,
};

const PATH: &str = "/pictures/red.bmp";

/// A bitmap of one red pixel, which is 1 cm wide and high.
fn red_pixel() -> Vec<u8> {
    let mut bytes = b"BM".to_vec();
    let header: [u32; 13] = [58, 0, 54, 40, 1, 1, 0x0018_0001, 0, 4, 100, 100, 0, 0];
    bytes.extend(header.iter().flat_map(|part| part.to_le_bytes()));
    bytes.extend([0, 0, 255, 0]);
    bytes
}

fn ask(rt: &mut Runtime, asked: Ask) {
    rt.handle_shell_action(&GuiShellAction::SketchImage(asked));
    frame(rt);
}

fn images(rt: &mut Runtime) -> Vec<GuiBrowserImage> {
    let browser = rt.build_frame_commands().browser;
    browser.expect("a browser").images
}

fn needed(rt: &mut Runtime) -> Option<usize> {
    rt.build_frame_commands().dimensions_needed
}

fn window(rt: &Runtime) -> Option<GuiSketchImageWindow> {
    rt.build_frame_commands().sketch_image_window
}

fn pick(rt: &mut Runtime, bytes: &[u8], linked: bool) {
    let files = rt.workspace.files_mut();
    files.insert(PATH, bytes.to_vec()).expect("a picture file");
    rt.start_command("Sketch.InsertImage").expect("the command");
    let path = PATH.into();
    ask(rt, Ask::PickFile { path, linked });
}

fn with_image() -> Runtime {
    with_image_at([1.0, 1.0])
}

/// A sketch with an image of 1 cm by 1 cm that has its upper left corner at `place`.
pub(in crate::runtime) fn with_image_at(place: [f64; 2]) -> Runtime {
    let mut rt = open_sketch();
    pick(&mut rt, &red_pixel(), true);
    click(&mut rt, place);
    rt
}

#[test]
fn each_click_places_the_picture_until_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_image();
    assert_eq!(rt.status_message(), "Select Sketch Point");
    click(&mut rt, [2.0, 1.0]);
    rt.escape_active_interaction();
    assert_eq!(rt.status_message(), "Ready");
    click(&mut rt, [3.0, 1.0]);
    let names: Vec<_> = images(&mut rt).into_iter().map(|row| row.name).collect();
    assert_eq!(names, ["Image1", "Image2"]);
    assert_eq!(needed(&mut rt), Some(8));
    rt.run_command_or_status("Edit.Undo");
    frame(&mut rt);
    assert_eq!((images(&mut rt).len(), needed(&mut rt)), (1, Some(4)));
}

#[test]
fn the_outline_is_at_the_pointer_while_the_picture_waits() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_image();
    drop(rt.take_sketch_preview());
    hover(&mut rt, [0.5, 0.5]);
    assert!(rt.take_sketch_preview().flatten().is_some());
    rt.escape_active_interaction();
    frame(&mut rt);
    let cleared = rt.take_sketch_preview();
    assert!(cleared.is_some(), "the window gets the change");
}

#[test]
fn a_cancelled_file_window_changes_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.InsertImage").expect("the command");
    assert_eq!(window(&rt), Some(GuiSketchImageWindow::File));
    ask(&mut rt, Ask::CancelFile);
    assert_eq!((window(&rt), rt.status_message()), (None, "Ready"));
    click(&mut rt, [1.0, 1.0]);
    assert!(images(&mut rt).is_empty());
}

#[test]
fn a_damaged_file_is_refused_with_its_name() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    pick(&mut rt, b"no picture", false);
    let notice = rt.build_frame_commands().sheet_notice.expect("a message");
    assert!(notice.text.contains("red.bmp is too large to insert"));
    rt.escape_active_interaction();
    click(&mut rt, [1.0, 1.0]);
    assert!(images(&mut rt).is_empty());
}

#[test]
fn each_property_is_one_step_of_undo() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_image();
    rt.escape_active_interaction();
    let image = images(&mut rt)[0].id.0;
    ask(&mut rt, Ask::OpenProperties(image));
    ask(&mut rt, Ask::Turn(image, GuiImageTurn::Left));
    ask(&mut rt, Ask::UseMask(image, true));
    let masked = |rt: &Runtime| match window(rt) {
        Some(GuiSketchImageWindow::Properties(shown)) => (shown.use_mask, shown.key),
        other => panic!("expected the properties, got {other:?}"),
    };
    assert_eq!(masked(&rt), (true, [255, 0, 0]), "the color of the picture");
    rt.escape_active_interaction();
    assert!(window(&rt).is_some(), "the window reads Escape itself");
    rt.run_command_or_status("Edit.Undo");
    frame(&mut rt);
    assert!(!masked(&rt).0);
    ask(&mut rt, Ask::CloseProperties);
    assert_eq!(window(&rt), None);
}

#[test]
fn an_update_reads_the_linked_file_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_image();
    let image = images(&mut rt)[0].id.0;
    ask(&mut rt, Ask::SetVisible(image, false));
    assert!(!images(&mut rt)[0].visible);
    let files = rt.workspace.files_mut();
    files.insert(PATH, b"no picture".to_vec()).expect("a file");
    ask(&mut rt, Ask::Update(image));
    assert!(rt.status_message().contains("expected a bitmap"));
}
