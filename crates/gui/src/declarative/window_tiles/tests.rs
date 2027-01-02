// SPDX-License-Identifier: GPL-2.0-only
//! The windows share the document area without a gap, and a click changes the front window (#4422).
use super::*;
use crate::application::document_tabs::windows::GuiDocumentWindow;
use oblikovati_api::wire::{ActivateDocumentArgs, DocumentInfo};
use std::sync::Arc;

fn activate(id: u64) -> GuiShellAction {
    GuiShellAction::ActivateDocument(ActivateDocumentArgs { id })
}

const AREA: WorkspaceArea = WorkspaceArea {
    left: 200.,
    top: 100.,
    right: 1000.,
    bottom: 700.,
};

fn row(id: u64, type_: &str) -> DocumentInfo {
    DocumentInfo {
        id,
        name: format!("Document{id}"),
        type_: type_.into(),
        sub_type: String::new(),
        dirty: false,
        active: id == 1,
        visible: true,
        express: false,
    }
}

/// A part in front, a drawing, and an assembly.
fn three_documents() -> GuiCommandState {
    GuiCommandState {
        document: Some(1),
        documents: vec![row(1, "part"), row(2, "drawing"), row(3, "assembly")],
        ..Default::default()
    }
}

fn arranged(arrangement: GuiWindowArrangement) -> WindowTiles {
    let mut tiles = WindowTiles::default();
    let mut actions = vec![GuiShellAction::ArrangeWindows(arrangement)];
    tiles.take_arrangement(&mut actions);
    assert!(actions.is_empty(), "the host does not get {actions:?}");
    tiles
}

fn size(area: WorkspaceArea) -> f32 {
    (area.right - area.left) * (area.bottom - area.top)
}

#[test]
fn tiles_fill_the_area_without_a_gap() {
    for arrangement in [
        GuiWindowArrangement::HorizontalTile,
        GuiWindowArrangement::VerticalTile,
    ] {
        let frames = frames(arrangement, AREA, 3);
        assert_eq!(frames.iter().copied().map(size).sum::<f32>(), size(AREA));
        for pair in frames.windows(2) {
            let below = pair[0].bottom == pair[1].top;
            assert!(below || pair[0].right == pair[1].left, "{pair:?}");
        }
    }
}

#[test]
fn four_views_have_the_top_above_the_front_and_the_right_beside_it() {
    let cells = frames(GuiWindowArrangement::FourView, AREA, 4);
    let places: Vec<_> = cells.iter().map(|it| [it.left, it.top]).collect();
    assert_eq!(
        places,
        [[600., 100.], [200., 100.], [200., 400.], [600., 400.]]
    );
    assert_eq!(cells.iter().copied().map(size).sum::<f32>(), size(AREA));
}

#[test]
fn a_named_view_has_its_name_in_the_title_bar() {
    let mut state = three_documents();
    state.window_views.insert(1, "Top".into());
    let mut tiles = arranged(GuiWindowArrangement::VerticalTile);
    tiles.place(AREA, &state, &[], false);
    let names: Vec<_> = tiles.placed.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(names, ["Document1 (Top)", "Document2", "Document3"]);
}

#[test]
fn a_cascade_leaves_each_caption_free_and_the_front_window_large() {
    let few = frames(GuiWindowArrangement::Cascade, AREA, 3);
    assert!(few.iter().all(|frame| size(*frame) == size(few[0])));
    assert_eq!(few[1].top - few[0].top, CAPTION_HEIGHT);
    assert_eq!([few[2].right, few[2].bottom], [AREA.right, AREA.bottom]);
    let many = frames(GuiWindowArrangement::Cascade, AREA, 60);
    assert!(many[59].bottom - many[59].top >= 299., "{:?}", many[59]);
}

#[test]
fn only_the_front_window_keeps_its_part_and_models_behind_it_ask_for_a_picture() {
    let state = three_documents();
    let mut tiles = arranged(GuiWindowArrangement::VerticalTile);
    let front = tiles.place(AREA, &state, &[], false);
    assert_eq!([front.left, front.top], [200., 100. + CAPTION_HEIGHT]);
    assert_eq!(front.right, 467.);
    let output = tiles.output([1.; 2], [1200, 800]);
    let pictures: Vec<_> = output
        .iter()
        .map(|it| (it.window, it.needs_picture))
        .collect();
    assert_eq!(pictures, [(1, false), (2, false), (3, true)]);
    assert_eq!(output[0].region, [200, 124, 467, 700]);
}

#[test]
fn one_window_home_and_restore_all_use_the_whole_area() {
    let mut state = three_documents();
    let mut tiles = arranged(GuiWindowArrangement::HorizontalTile);
    assert_eq!(tiles.place(AREA, &state, &[], true), AREA);
    assert_eq!(tiles.place(AREA, &state, &[2, 3], false), AREA);
    assert_ne!(tiles.place(AREA, &state, &[], false), AREA);
    let mut restore = vec![GuiShellAction::ArrangeWindows(
        GuiWindowArrangement::Restored,
    )];
    tiles.take_arrangement(&mut restore);
    assert_eq!(tiles.place(AREA, &state, &[], false), AREA);
    assert!(tiles.output([1.; 2], [1200, 800]).is_empty());
    let tile = GuiShellAction::ArrangeWindows(GuiWindowArrangement::VerticalTile);
    assert!(tile.enabled(&state));
    state.documents.truncate(1);
    assert!(!tile.enabled(&state));
}

#[test]
fn two_windows_of_one_document_are_two_tiles() {
    let mut state = three_documents();
    state.documents.truncate(1);
    let window = |id, number| GuiDocumentWindow {
        id,
        document: 1,
        number,
    };
    state.document_windows = vec![window(1, 1), window(90, 2)];
    state.active_window = Some(90);
    let mut tiles = arranged(GuiWindowArrangement::VerticalTile);
    let front = tiles.place(AREA, &state, &[], false);
    assert_eq!(front.left, 600.);
    let output = tiles.output([1.; 2], [1200, 800]);
    assert_eq!([output[0].window, output[1].window], [1, 90]);
    assert!(output[0].needs_picture && !output[1].needs_picture);
}

fn click(tiles: &mut WindowTiles, state: &GuiCommandState, at: [f32; 2]) -> Vec<GuiShellAction> {
    let mut context = crate::test_context::create();
    context.set_ini_filename(None);
    context.io_mut().display_size = [1200., 800.];
    context.fonts().build_rgba32_texture();
    let mut actions = Vec::new();
    for pressed in [false, false, true] {
        let io = context.io_mut();
        io.add_mouse_pos_event(at);
        io.add_mouse_button_event(imgui::MouseButton::Left, pressed);
        let ui = context.frame();
        tiles.place(AREA, state, &[], false);
        tiles.panel(ui, state, &mut actions);
        context.render();
    }
    actions
}

#[test]
fn a_click_on_a_window_behind_brings_it_to_the_front() {
    let state = three_documents();
    let wanted = |id| vec![activate(id)];
    let mut side_by_side = arranged(GuiWindowArrangement::VerticalTile);
    assert_eq!(click(&mut side_by_side, &state, [600., 400.]), wanted(2));
    assert_eq!(click(&mut side_by_side, &state, [900., 110.]), wanted(3));
    assert!(click(&mut side_by_side, &state, [300., 110.]).is_empty());
    let mut cascade = arranged(GuiWindowArrangement::Cascade);
    assert_eq!(click(&mut cascade, &state, [400., 110.]), wanted(2));
    assert_eq!(click(&mut cascade, &state, [400., 135.]), wanted(3));
}

#[test]
fn each_picture_has_its_own_texture_until_its_window_closes() {
    let mut state = three_documents();
    let picture = GuiAtlas {
        extent: [1, 1],
        rgba: Arc::new(vec![[255; 4]]),
    };
    let base = GuiTextureResources::new(picture.clone(), []).unwrap();
    let mut tiles = arranged(GuiWindowArrangement::VerticalTile);
    tiles.place(AREA, &state, &[], false);
    tiles.receive_picture(3, picture);
    let bound = tiles.frame_resources(base.clone()).unwrap();
    assert!(bound.source(picture_key(2).unwrap()).is_ok());
    state.documents.pop();
    tiles.place(AREA, &state, &[], false);
    assert_eq!(tiles.frame_resources(base.clone()).unwrap(), base);
}
