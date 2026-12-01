// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, staging, UI dispatch, and pixel-verification helpers for `features/sketch/image`.
use super::super::super::ApplicationWorld;
use crate::owner::sketch_tools_gui::sketch_image::props::resolve_image_decoded;
use crate::sketch_image_decode::render_oriented_rgba;
use crate::work_sketch::HeadSketchWork as _;
use oblikovati_gui::GuiSketchImageAction;
use oblikovati_model::document_sketch::{DocumentSketchId, SketchImage};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct ImageTestState {
    pub working_doc: Option<PathBuf>,
    pub stage_dir: Option<PathBuf>,
    pub working_i_bmp: Option<PathBuf>,
    pub working_i_updated_bmp: Option<PathBuf>,
    pub working_p_png: Option<PathBuf>,
    pub saved_anchor: Option<[f64; 2]>,
    pub saved_size: Option<[f64; 2]>,
    pub measured_lengths: Vec<f64>,
    pub baseline_phase_flip: Option<bool>,
}

thread_local! {
    pub(super) static STATE: RefCell<ImageTestState> = RefCell::new(ImageTestState::default());
}

pub(super) fn reset_state() {
    STATE.with(|s| *s.borrow_mut() = ImageTestState::default());
}

pub(super) fn fixture_path(rel: &str) -> PathBuf {
    super::super::super::scenario_root().join(rel)
}

pub(super) fn open_image_fixture(world: &mut ApplicationWorld, rel: &str, sketch_name: &str) {
    reset_state();
    let source = fixture_path(rel);
    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("sketch-image.opd");
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = find_sketch_id(world, document, sketch_name);
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit {sketch_name} in {rel}: {err}"));
    world.pump(Vec::new());
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 });
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    STATE.with(|s| s.borrow_mut().working_doc = Some(dest));
}

pub(super) fn find_sketch_id(
    world: &mut ApplicationWorld,
    document: u64,
    sketch_name: &str,
) -> DocumentSketchId {
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .expect("opened fixture session");
    session
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == sketch_name)
        .unwrap_or_else(|| panic!("expected {sketch_name} in document {document}"))
        .id()
}

pub(super) fn stage_writable_images(world: &mut ApplicationWorld) {
    let dir = world.scratch_folder().join("staged-images");
    std::fs::create_dir_all(&dir).expect("create staged image dir");
    let copy_one = |name: &str| {
        let src = fixture_path(&format!("fixtures/cad/sketch-image/{name}"));
        let dst = dir.join(name);
        std::fs::copy(&src, &dst).unwrap_or_else(|err| panic!("stage {src:?} -> {dst:?}: {err}"));
        dst
    };
    let i_bmp = copy_one("i.bmp");
    let i_upd = copy_one("i-updated.bmp");
    let p_png = copy_one("p.png");
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.stage_dir = Some(dir);
        st.working_i_bmp = Some(i_bmp);
        st.working_i_updated_bmp = Some(i_upd);
        st.working_p_png = Some(p_png);
    });
}

pub(super) fn dispatch_image(world: &mut ApplicationWorld, action: GuiSketchImageAction) {
    world
        .app()
        .owner
        .sketch_image_from_gui(action)
        .expect("dispatch sketch image action");
    world.pump(Vec::new());
}

pub(super) fn insert_image_file(
    world: &mut ApplicationWorld,
    path: &Path,
    link: bool,
    anchor: [f64; 2],
    exit_placement: bool,
) {
    dispatch_image(world, GuiSketchImageAction::Start);
    dispatch_image(
        world,
        GuiSketchImageAction::SelectFile(path.display().to_string()),
    );
    dispatch_image(world, GuiSketchImageAction::SetLink(link));
    dispatch_image(world, GuiSketchImageAction::ConfirmChooser);
    let pixel = sketch_pixel(world, anchor);
    click_viewport(world, pixel);
    if exit_placement {
        world.escape();
    }
}

pub(super) fn image_state(world: &mut ApplicationWorld) -> oblikovati_gui::GuiSketchImageState {
    world.state().sketch_image.clone()
}

pub(in crate::native::gui_loop_tests::application_bdd) fn any_hidden_image(
    world: &mut ApplicationWorld,
) -> bool {
    world
        .state()
        .browser
        .as_ref()
        .is_some_and(|b| b.images.iter().any(|r| !r.visible))
}

pub(in crate::native::gui_loop_tests::application_bdd) fn type_scale_factor_two(
    world: &mut ApplicationWorld,
) -> bool {
    if world.state().sketch_scale.is_none() {
        return false;
    }
    let _ = world.app().owner.sketch_scale_from_gui(
        oblikovati_gui::GuiSketchScaleAction::SelectRecentFactor("2".into()),
    );
    world.pump(Vec::new());
    true
}

pub(super) fn sketch_pixel(world: &mut ApplicationWorld, point: [f64; 2]) -> [i32; 2] {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    crate::HeadWindow::sketch_pixel(&world.app().window, edit.plane, point)
        .expect("project sketch point")
}

pub(super) fn click_viewport(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
}

pub(super) fn active_images(world: &mut ApplicationWorld) -> Vec<SketchImage> {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("active document session");
    session
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("active sketch")
        .images()
        .to_vec()
}

pub(super) fn find_image_by_name(world: &mut ApplicationWorld, name: &str) -> SketchImage {
    active_images(world)
        .into_iter()
        .find(|img| img.display_name() == name)
        .unwrap_or_else(|| panic!("expected {name} in active sketch"))
}

/// Render an image with its current orientation and mask; returns `(w, h, rgba)`.
pub(super) fn rendered_image_rgba(image: &SketchImage) -> (u32, u32, Vec<u8>) {
    let decoded = resolve_image_decoded(image).expect("decode sketch image");
    render_oriented_rgba(
        &decoded,
        image.orientation,
        image.use_mask,
        image.chroma_key,
    )
}

/// Return `[TL, TR, BL, BR]` RGBA pixels of the rendered oriented image.
pub(super) fn rendered_corners(image: &SketchImage) -> [[u8; 4]; 4] {
    let (w, h, rgba) = rendered_image_rgba(image);
    let px = |x: u32, y: u32| -> [u8; 4] {
        let i = (y as usize * w as usize + x as usize) * 4;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    };
    [px(0, 0), px(w - 1, 0), px(0, h - 1), px(w - 1, h - 1)]
}

pub(super) fn classify_color([r, g, b, a]: [u8; 4]) -> &'static str {
    if a == 0 {
        return "masked";
    }
    if r > 200 && g > 200 && b > 200 {
        "white"
    } else if r > 180 && g > 140 && b < 80 {
        "yellow"
    } else if r < 80 && g > 180 && b > 180 {
        "cyan"
    } else if r > 180 && g < 80 && b < 80 {
        "red"
    } else if r < 80 && g > 160 && b < 120 {
        "green"
    } else if r < 80 && g < 120 && b > 180 {
        "blue"
    } else {
        "other"
    }
}

/// Whether the dark center bar in `i.bmp` is vertical (taller than wide).
pub(super) fn dark_bar_is_vertical(image: &SketchImage) -> bool {
    let (w, h, rgba) = rendered_image_rgba(image);
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (w, 0u32, h, 0u32);
    for y in 0..h {
        for x in 0..w {
            let i = (y as usize * w as usize + x as usize) * 4;
            if rgba[i] < 60 && rgba[i + 1] < 60 && rgba[i + 2] < 60 && rgba[i + 3] > 0 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    max_y.saturating_sub(min_y) > max_x.saturating_sub(min_x)
}

pub(super) fn save_and_close_working_doc(world: &mut ApplicationWorld) -> PathBuf {
    let doc_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document");
    let path = STATE
        .with(|s| s.borrow().working_doc.clone())
        .expect("working doc path");
    if world.app().owner.active_sketch_edit().is_some() {
        world
            .app()
            .owner
            .finish_sketch_edit()
            .expect("finish sketch edit before save");
        world.pump(Vec::new());
    }
    world
        .app()
        .owner
        .document_host()
        .save_as_path(doc_id, &path)
        .expect("save working document");
    world.pump(Vec::new());
    use crate::work::HeadWork as _;
    world
        .app()
        .owner
        .close_document_from_gui(&oblikovati_api::wire::CloseDocumentArgs {
            id: doc_id,
            ..Default::default()
        })
        .expect("close working document");
    world.pump(Vec::new());
    path
}
