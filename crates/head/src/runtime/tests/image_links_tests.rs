// SPDX-License-Identifier: GPL-2.0-only
//! A linked image follows its file, and the user answers for a missing file (#4430).

use crate::runtime::tests::sketch_tool_input_tests::{Runtime, click, frame, open_sketch};
use oblikovati_gui::{
    GuiMissingImage, GuiShellAction, GuiSketchImageAction as Ask, GuiSketchImageWindow,
};
use oblikovati_viewport::ViewportEvent;

const PATH: &str = "/pictures/red.bmp";
const RED: [u8; 3] = [0, 0, 255];

/// A bitmap of one pixel, which is 1 cm wide and high. The file has blue before green and red.
fn pixel(color: [u8; 3]) -> Vec<u8> {
    let mut bytes = b"BM".to_vec();
    let header: [u32; 13] = [58, 0, 54, 40, 1, 1, 0x0018_0001, 0, 4, 100, 100, 0, 0];
    bytes.extend(header.iter().flat_map(|part| part.to_le_bytes()));
    bytes.extend(color);
    bytes.push(0);
    bytes
}

fn put(rt: &mut Runtime, path: &str, color: [u8; 3]) {
    let files = rt.workspace.files_mut();
    files.insert(path, pixel(color)).expect("a picture file");
}

fn ask(rt: &mut Runtime, asked: Ask) {
    rt.handle_shell_action(&GuiShellAction::SketchImage(asked));
    frame(rt);
}

fn with_linked_image() -> Runtime {
    let mut rt = open_sketch();
    put(&mut rt, PATH, RED);
    rt.start_command("Sketch.InsertImage").expect("the command");
    let (path, linked) = (PATH.into(), true);
    ask(&mut rt, Ask::PickFile { path, linked });
    click(&mut rt, [1.0, 1.0]);
    rt.escape_active_interaction();
    rt
}

fn missing(rt: &Runtime) -> Option<GuiMissingImage> {
    match rt.build_frame_commands().sketch_image_window? {
        GuiSketchImageWindow::Missing(missing) => Some(missing),
        other => panic!("expected the missing file, got {other:?}"),
    }
}

/// Look for the files again, as after the document opens.
fn reopen(rt: &mut Runtime) {
    rt.frame.image_links = Default::default();
    rt.find_missing_images().expect("the files");
}

#[test]
fn the_view_follows_a_file_when_the_window_gets_the_keys() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_linked_image();
    let is_new = |rt: &mut Runtime| rt.workspace.follow_picture_files().unwrap();
    put(&mut rt, PATH, [255, 255, 0]);
    frame(&mut rt);
    assert!(is_new(&mut rt), "a frame does not read the files");
    put(&mut rt, PATH, RED);
    rt.push_viewport_event(ViewportEvent::Focus(true));
    frame(&mut rt);
    assert!(!is_new(&mut rt), "the runtime read the file");
}

#[test]
fn a_missing_file_is_asked_for_until_the_user_gives_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_linked_image();
    reopen(&mut rt);
    assert_eq!(missing(&rt), None, "the file is at its place");
    rt.workspace.files_mut().remove(PATH);
    reopen(&mut rt);
    assert_eq!(missing(&rt).expect("the window").file, PATH);
    ask(&mut rt, Ask::ResolveLink("/pictures/none.bmp".into()));
    assert!(missing(&rt).is_some(), "a refused file keeps the window");
    put(&mut rt, "/pictures/blue.bmp", [255, 0, 0]);
    ask(&mut rt, Ask::ResolveLink("/pictures/blue.bmp".into()));
    assert_eq!(missing(&rt), None);
    reopen(&mut rt);
    assert_eq!(missing(&rt), None, "the image has the new file");
}

#[test]
fn skip_keeps_the_document_and_does_not_ask_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_linked_image();
    rt.workspace.files_mut().remove(PATH);
    reopen(&mut rt);
    ask(&mut rt, Ask::SkipLink);
    assert_eq!(missing(&rt), None);
    rt.find_missing_images().expect("the files");
    assert_eq!(missing(&rt), None);
    assert_eq!(rt.workspace.missing_pictures().unwrap(), [PATH]);
}
