// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for linked image refresh, explicit Update, Resolve Link Skip, and unlinked PNG reopen.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchImageAction;

#[given(
    "writable copies of `fixtures/cad/sketch-image/i.bmp`, `fixtures/cad/sketch-image/i-updated.bmp` and `fixtures/cad/sketch-image/p.png` are staged in a temporary directory"
)]
fn stage_writable_copies(world: &mut ApplicationWorld) {
    stage_writable_images(world);
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1; a writable copy of i-updated.bmp is available for replacement"
)]
fn insert_linked_i_bmp_for_update(world: &mut ApplicationWorld) {
    let path = STATE
        .with(|s| s.borrow().working_i_bmp.clone())
        .expect("staged i.bmp");
    insert_image_file(world, &path, true, [0.0, 0.0], true);
}

#[given("Image1 was inserted with Link checked from the generated i.bmp")]
fn verify_image1_linked(world: &mut ApplicationWorld) {
    let img1 = find_image_by_name(world, "Image1");
    assert!(img1.linked);
    assert!(img1.reference.ends_with("i.bmp"));
}

#[when("the controlled source fixture replaces the working i.bmp bytes with i-updated.bmp")]
fn replace_i_bmp_with_updated(world: &mut ApplicationWorld) {
    let _ = world;
    let (dst, src) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.working_i_bmp.clone().expect("working i.bmp"),
            st.working_i_updated_bmp
                .clone()
                .expect("working i-updated.bmp"),
        )
    });
    std::fs::copy(&src, &dst).expect("overwrite working i.bmp with i-updated.bmp");
}

#[then("the next reference already shows cyan before explicit Update")]
fn next_reference_shows_cyan(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let img1 = find_image_by_name(world, "Image1");
    assert_image_has_cyan_background(&img1);
}

#[when("the user invoke Image1 Update")]
fn invoke_image1_update(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img1 = find_image_by_name(world, "Image1");
    dispatch_image(
        world,
        GuiSketchImageAction::UpdateLinked {
            sketch: edit.sketch,
            image: img1.id,
        },
    );
}

#[then("the menu closes with the cyan image still visible")]
fn menu_closes_cyan_visible(world: &mut ApplicationWorld) {
    let img1 = find_image_by_name(world, "Image1");
    assert!(img1.visible);
    assert_image_has_cyan_background(&img1);
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1, replaces its bytes with i-updated.bmp, updates the image, saves the working native document, closes it, and temporarily renames only that working i.bmp"
)]
fn stage_linked_missing_reopen(world: &mut ApplicationWorld) {
    let (i_bmp, i_upd) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.working_i_bmp.clone().expect("working i.bmp"),
            st.working_i_updated_bmp
                .clone()
                .expect("working i-updated.bmp"),
        )
    });
    insert_image_file(world, &i_bmp, true, [0.0, 0.0], true);
    std::fs::copy(&i_upd, &i_bmp).expect("replace i.bmp with i-updated.bmp");
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img1 = find_image_by_name(world, "Image1");
    dispatch_image(
        world,
        GuiSketchImageAction::UpdateLinked {
            sketch: edit.sketch,
            image: img1.id,
        },
    );
    let _ = save_and_close_working_doc(world);
    let renamed = i_bmp.with_extension("bmp.hidden");
    std::fs::rename(&i_bmp, &renamed).expect("temporarily rename working i.bmp");
}

#[given("the working native document is saved and closed with linked i.bmp")]
fn verify_saved_and_closed(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_none());
}

#[given("only that generated source is temporarily renamed")]
fn verify_only_i_bmp_renamed(world: &mut ApplicationWorld) {
    let _ = world;
    let i_bmp = STATE
        .with(|s| s.borrow().working_i_bmp.clone())
        .expect("working i.bmp");
    assert!(!i_bmp.exists());
}

#[when("the user reopens the working native document")]
fn reopen_working_native_doc(world: &mut ApplicationWorld) {
    let path = STATE
        .with(|s| s.borrow().working_doc.clone())
        .expect("working doc path");
    use crate::work::HeadWork as _;
    world
        .app()
        .owner
        .open_document_from_gui(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: path.display().to_string(),
            ..Default::default()
        })
        .expect("reopen working native document");
    world.pump(Vec::new());
}

#[then("Resolve Link identifies i.bmp and its containing saved native document")]
fn resolve_link_identifies_missing_i_bmp(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let resolve = st
        .resolve_link
        .as_ref()
        .expect("Resolve Link dialog should be open");
    assert_eq!(resolve.missing_file, "i.bmp");
    let doc_path = STATE
        .with(|s| s.borrow().working_doc.clone())
        .expect("working doc");
    assert!(
        resolve
            .document_path
            .contains(doc_path.file_name().unwrap().to_str().unwrap())
    );
}

#[when("the user click Skip")]
fn click_resolve_link_skip(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::ResolveLinkSkip);
}

#[then("the native document opens and the saved cyan image remains visible")]
fn document_opens_saved_cyan_visible(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_image.resolve_link.is_none());
    let doc_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("reopened active document");
    let sketch_id = find_sketch_id(world, doc_id, "Sketch2");
    world
        .app()
        .owner
        .begin_sketch_edit(doc_id, sketch_id)
        .expect("edit reopened Sketch2");
    world.pump(Vec::new());
    let img1 = find_image_by_name(world, "Image1");
    assert!(img1.visible);
    assert_image_has_cyan_background(&img1);
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1 and a writable copy of p.png with Link unchecked as Image2, saves and closes the working native document, and temporarily renames only the working p.png"
)]
fn stage_linked_i_bmp_and_unlinked_p_png(world: &mut ApplicationWorld) {
    let (i_bmp, p_png) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.working_i_bmp.clone().expect("working i.bmp"),
            st.working_p_png.clone().expect("working p.png"),
        )
    });
    insert_image_file(world, &i_bmp, true, [-2.0, 0.0], true);
    insert_image_file(world, &p_png, false, [3.0, 0.0], true);
    let _ = save_and_close_working_doc(world);
    let renamed = p_png.with_extension("png.hidden");
    std::fs::rename(&p_png, &renamed).expect("temporarily rename working p.png");
}

#[given("the saved native document contains linked Image1 and Link-unchecked PNG Image2")]
fn verify_doc_saved_for_unlinked_png(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_none());
}

#[given("the linked BMP source is available and only the PNG source is withheld")]
fn verify_bmp_available_png_withheld(world: &mut ApplicationWorld) {
    let _ = world;
    let (i_bmp, p_png) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.working_i_bmp.clone().expect("working i.bmp"),
            st.working_p_png.clone().expect("working p.png"),
        )
    });
    assert!(i_bmp.exists());
    assert!(!p_png.exists());
}

#[then("it opens directly with both image renderings")]
fn opens_directly_with_both_images(world: &mut ApplicationWorld) {
    let doc_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("reopened document");
    let sketch_id = find_sketch_id(world, doc_id, "Sketch2");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("session");
    let imgs = session
        .snapshot()
        .sketches
        .get(sketch_id)
        .expect("Sketch2")
        .images();
    assert_eq!(imgs.len(), 2);
    for img in imgs {
        let (w, h, _) = rendered_image_rgba(img);
        assert!(w > 0 && h > 0);
    }
}

#[then("no Resolve Link prompt for p.png appears")]
fn no_resolve_link_prompt(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_image.resolve_link.is_none());
}

#[when("the user edit Sketch2")]
fn edit_sketch2(world: &mut ApplicationWorld) {
    let doc_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document");
    let sketch_id = find_sketch_id(world, doc_id, "Sketch2");
    world
        .app()
        .owner
        .begin_sketch_edit(doc_id, sketch_id)
        .expect("edit Sketch2");
    world.pump(Vec::new());
}

#[then("Image1 and Image2 remain")]
fn image1_and_image2_remain(world: &mut ApplicationWorld) {
    let imgs = active_images(world);
    assert_eq!(imgs.len(), 2);
    assert_eq!(imgs[0].display_name(), "Image1");
    assert_eq!(imgs[1].display_name(), "Image2");
}

fn assert_image_has_cyan_background(image: &oblikovati_model::document_sketch::SketchImage) {
    let (w, h, rgba) = rendered_image_rgba(image);
    // Sample a background pixel away from corners and center bar (e.g. x = w/2, y = 2).
    let i = (2 * w as usize + (w as usize / 2)) * 4;
    let pixel = [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]];
    assert_eq!(
        classify_color(pixel),
        "cyan",
        "expected cyan background pixel, got {pixel:?} (size {w}x{h})"
    );
}

#[when("the user toggle Image2 Visibility off")]
#[when("the user toggle Visibility on")]
fn toggle_image2_visibility(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img2 = find_image_by_name(world, "Image2");
    dispatch_image(
        world,
        GuiSketchImageAction::ToggleVisibility {
            sketch: edit.sketch,
            image: img2.id,
        },
    );
}

#[then("its bitmap is hidden and its browser node remains")]
fn bitmap_hidden_browser_remains(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(!img2.visible);
    let row = world
        .state()
        .browser
        .as_ref()
        .and_then(|b| b.images.iter().find(|r| r.name == "Image2").cloned())
        .expect("Image2 browser row should remain");
    assert!(!row.visible);
}

#[when("the user reopen the menu")]
fn reopen_browser_menu(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("its bitmap returns")]
fn bitmap_returns(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(img2.visible);
}
