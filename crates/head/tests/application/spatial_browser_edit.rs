// SPDX-License-Identifier: GPL-2.0-only
use super::ApplicationWorld;
use crate::HeadSketchWork;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchPlacement},
    history::DocumentSketchCreation,
    sketch::{SketchEntityId, SketchPlane},
    spatial_sketch::SpatialSketch,
};
use oblikovati_viewport::{
    ViewportButton, ViewportCamera, ViewportEvent, ViewportInput, ViewportKey,
};

const POINT: [i32; 3] = [-9, -12, 9];
const PLANAR_NAME: &str = "Tilted planar control";

#[test]
fn native_browser_reopens_spatial_edit_and_keeps_planar_camera_behavior() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("browser-spatial.opd");
    let mut world = ApplicationWorld::new();
    let document = open_part(&mut world, &path);
    let (planar, plane) = add_planar_control(&mut world, document);
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Start);
    world.pump(Vec::new());
    let point =
        world
            .app()
            .owner
            .add_spatial_free_point_for_test(document, POINT.map(f64::from), false);
    world.pump(Vec::new());
    let original = active_spatial(&mut world, document);
    let name = original.name().unwrap().to_owned();
    save_and_reopen(&mut world, &path, document, &original);
    set_front_camera(&mut world);

    let reopened = world.state().document.unwrap();
    let before = generation(&mut world, reopened);
    let original_camera = camera(&mut world);
    reopen_by_double_click(&mut world, &name);
    assert_eq!(world.state().active_spatial_sketch, Some(original.id()));
    assert_eq!(generation(&mut world, reopened), before);
    assert_eq!(camera(&mut world), original_camera);
    assert!(world.app().owner.active_sketch_edit().is_none());
    move_then_undo(&mut world, reopened, point, before);

    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Finish);
    world.pump(Vec::new());
    let after_undo = generation(&mut world, reopened);
    reopen_by_menu(&mut world, &name);
    assert_eq!(generation(&mut world, reopened), after_undo);
    assert_eq!(world.state().active_spatial_sketch, Some(original.id()));
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Finish);
    world.pump(Vec::new());
    assert_eq!(generation(&mut world, reopened), after_undo);

    reopen_by_double_click(&mut world, PLANAR_NAME);
    let editing = world.app().owner.active_sketch_edit().unwrap();
    assert_eq!(editing.sketch, planar);
    assert_eq!(editing.plane, plane);
    assert!(world.state().active_spatial_sketch.is_none());
    assert_ne!(camera(&mut world), original_camera);
    world.click_text("Finish Sketch");
    assert_eq!(camera(&mut world), original_camera);
    assert_eq!(generation(&mut world, reopened), after_undo);
    world.close();
}

#[test]
fn native_spatial_browser_edit_refuses_an_inactive_document_with_the_same_sketch_id() {
    let directory = tempfile::tempdir().unwrap();
    let mut world = ApplicationWorld::new();
    let outside = open_part(&mut world, &directory.path().join("first.opd"));
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Start);
    world.pump(Vec::new());
    let old_sketch = world.state().active_spatial_sketch.unwrap();
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Finish);
    world.pump(Vec::new());

    let active = open_part(&mut world, &directory.path().join("second.opd"));
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Start);
    world.pump(Vec::new());
    let current_sketch = world.state().active_spatial_sketch.unwrap();
    assert_eq!(old_sketch, current_sketch);
    assert_ne!(outside, active);
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Finish);
    world.pump(Vec::new());

    let before = generation(&mut world, active);
    let cause = world
        .app()
        .owner
        .edit_existing_sketch_from_gui(outside, old_sketch)
        .unwrap_err();
    assert!(cause.contains("expected active document"));
    assert_eq!(generation(&mut world, active), before);
    assert!(world.state().active_spatial_sketch.is_none());
    reopen_by_double_click(&mut world, "3D Sketch1");
    assert_eq!(world.state().document, Some(active));
    assert_eq!(world.state().active_spatial_sketch, Some(current_sketch));
    world.close();
}

fn open_part(world: &mut ApplicationWorld, path: &std::path::Path) -> u64 {
    let document = super::super::scene_tests::open_native_part(&mut world.app().owner, path);
    world.pump(Vec::new());
    document
}

fn add_planar_control(
    world: &mut ApplicationWorld,
    document: u64,
) -> (DocumentSketchId, SketchPlane) {
    let plane =
        SketchPlane::new([0., 0., 3.], [1., 0., 0.], [0., 0., 1.], Default::default()).unwrap();
    let sketch = world
        .app()
        .owner
        .create_sketch_for_edit(
            document,
            &DocumentSketchCreation {
                name: PLANAR_NAME.into(),
                placement: SketchPlacement::Fixed(plane),
                orientation: None,
                project_origin: true,
            },
        )
        .unwrap();
    world.pump(Vec::new());
    world.click_text("Finish Sketch");
    (sketch, plane)
}

fn save_and_reopen(
    world: &mut ApplicationWorld,
    path: &std::path::Path,
    document: u64,
    original: &SpatialSketch,
) {
    use crate::HeadWork;
    use oblikovati_api::wire::{CloseDocumentArgs, OpenDocumentArgs};
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Finish);
    world.pump(Vec::new());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Key {
        key: ViewportKey::Save,
        pressed: true,
    })]);
    world
        .app()
        .owner
        .close_document_from_gui(&CloseDocumentArgs {
            id: document,
            force: false,
        })
        .unwrap();
    world.pump(Vec::new());
    world
        .app()
        .owner
        .open_document_from_gui(&OpenDocumentArgs {
            full_document_name: path.display().to_string(),
            visible: true,
            express: false,
            defer_content: false,
        })
        .unwrap();
    world.pump(Vec::new());
    let reopened = world.state().document.unwrap();
    let restored = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(reopened)
        .unwrap()
        .snapshot()
        .sketches
        .spatial(original.id())
        .unwrap()
        .clone();
    assert!(restored.same_recipe(original));
}

fn set_front_camera(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .set_camera(ViewportCamera {
            eye: [0., 0., 30.],
            scale: 36.,
            ..Default::default()
        })
        .unwrap();
    world.pump(Vec::new());
}

fn move_then_undo(
    world: &mut ApplicationWorld,
    document: u64,
    point: SketchEntityId,
    before_gen: u64,
) {
    let before = active_spatial(world, document);
    let [x, y] = world
        .app()
        .window
        .native
        .view
        .model_pixel(POINT.map(f64::from))
        .unwrap();
    world.drag([x, y], [x - 24, y + 32]);
    let moved = active_spatial(world, document);
    assert_eq!(generation(world, document), before_gen + 1);
    assert_ne!(moved.point(point).unwrap().position, POINT.map(f64::from));
    world.pump(vec![ViewportEvent::Input(ViewportInput::Key {
        key: ViewportKey::Undo,
        pressed: true,
    })]);
    assert!(active_spatial(world, document).same_recipe(&before));
}

fn active_spatial(world: &mut ApplicationWorld, document: u64) -> SpatialSketch {
    let id = world.state().active_spatial_sketch.unwrap();
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .snapshot()
        .sketches
        .spatial(id)
        .unwrap()
        .clone()
}

fn reopen_by_double_click(world: &mut ApplicationWorld, name: &str) {
    let at = super::diagnostics::pointer_pixels(world.run(name).center());
    world.pump(crate::native::gui_loop_tests::pointer_click_events(at, 2));
    world.pump(Vec::new());
}

fn reopen_by_menu(world: &mut ApplicationWorld, name: &str) {
    let position = super::diagnostics::pointer_pixels(world.run(name).center());
    world.pump(
        [true, false]
            .into_iter()
            .map(|pressed| {
                ViewportEvent::Input(ViewportInput::Button {
                    button: ViewportButton::Right,
                    pressed,
                    position,
                    modifiers: Default::default(),
                })
            })
            .collect(),
    );
    world.click_text("Edit 3D Sketch");
}

fn generation(world: &mut ApplicationWorld, document: u64) -> u64 {
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation()
}

fn camera(world: &mut ApplicationWorld) -> ViewportCamera {
    world.app().window.native.view.camera_state().unwrap()
}
