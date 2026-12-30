// SPDX-License-Identifier: GPL-2.0-only
//! A pointer that tries each position of the window finds all controls of a dialog (#4308).
use super::*;
use crate::{
    GuiConstraintDialogKind as Notice, GuiConstraintDialogState, GuiConstraintFilters,
    GuiCurvatureChange, GuiDrawingPrompt, GuiInputEvent, GuiNoticedDimension, GuiPointerButton,
    GuiSectionManipulationMode as Manipulation, GuiSectionStage as Stage, GuiSectionViewAction,
    GuiSectionViewMode as Mode, GuiSectionViewSession, GuiSketchMoveAction as Move,
    GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage, GuiSketchMoveStatus,
};
use oblikovati_api::types::{INFERENCE_SCOPE_CURRENT_COMMAND, INFERENCE_SCOPE_SELECTED_GEOMETRY};
use oblikovati_command_core::PromptFrequency;
use oblikovati_command_core::{ApplicationPrompt, CurvatureCombLook};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};

const DISPLAY: [f32; 2] = [1280., 720.];
/// Smaller than the smallest control, thus the sweep misses no button.
const STEP: [f32; 2] = [14., 9.];

struct DialogFixture {
    context: crate::test_context::TestContext,
    dialogs: OperationDialogs,
    request: GuiFrameRequest,
    icons: crate::icons::GuiRibbonIcons,
    marking_menu_enabled: bool,
    opens: Option<OperationWindow>,
    point: [&'static str; 2],
}

impl DialogFixture {
    fn new(commands: GuiCommandState) -> Self {
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        context.io_mut().display_size = DISPLAY;
        context.fonts().build_rgba32_texture();
        Self {
            context,
            dialogs: OperationDialogs::default(),
            request: GuiFrameRequest {
                extent: DISPLAY.map(|size| size as u32),
                events: Vec::new(),
                commands,
                status: None,
                delta_seconds: 1. / 60.,
                framebuffer_scale: [1.; 2],
            },
            icons: crate::icons::GuiRibbonIcons::new().unwrap(),
            marking_menu_enabled: true,
            opens: None,
            point: [""; 2],
        }
    }

    /// Draw one frame; the answer tells if the pointer is over a control.
    fn frame(&mut self, events: &[GuiInputEvent], actions: &mut Vec<GuiShellAction>) -> bool {
        self.context.io_mut().delta_time = self.request.delta_seconds;
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        if let Some(window) = self.opens {
            self.dialogs.open(window);
            self.dialogs.precise_input.set_values(self.point);
        }
        self.dialogs.sync_before_docking(&self.request.commands);
        let ui = self.context.frame();
        let look = viewport_menu::ViewportMenuLook {
            icons: &self.icons,
            marking_menu_enabled: self.marking_menu_enabled,
            can_repeat_wheel: false,
        };
        self.dialogs.draw(ui, &self.request, &look, actions);
        let over_control = ui.is_any_item_hovered();
        self.context.render();
        over_control
    }

    /// Click each control in the area, and collect what the dialogs ask for.
    fn click_all(&mut self, [left, top, right, bottom]: [f32; 4]) -> Vec<GuiShellAction> {
        let mut found = Vec::new();
        for _ in 0..3 {
            self.frame(&[], &mut found);
        }
        let mut y = top;
        while y < bottom {
            let mut x = left;
            while x < right {
                self.click([x, y], &mut found);
                x += STEP[0];
            }
            y += STEP[1];
        }
        found
    }

    fn click(&mut self, at: [f32; 2], found: &mut Vec<GuiShellAction>) {
        if !self.frame(&[GuiInputEvent::PointerMoved(at)], found) {
            return;
        }
        let before = found.len();
        for pressed in [true, false] {
            let button = GuiPointerButton::Left;
            self.frame(&[GuiInputEvent::PointerButton { button, pressed }], found);
        }
        if found.len() > before {
            // The host did not change the state, thus the dialog must open again.
            self.dialogs = OperationDialogs::default();
            self.frame(&[], found);
            self.frame(&[], found);
        }
    }
}

const WHOLE: [f32; 4] = [0., 0., DISPLAY[0], DISPLAY[1]];

fn moving(stage: GuiSketchMoveStage) -> GuiCommandState {
    GuiCommandState {
        sketch_move: Some(GuiSketchMoveStatus {
            stage,
            selection_count: 1,
            optimize_single: false,
            copy: false,
            dim_policy: GuiSketchMoveDimPolicy::Prompt,
            geom_policy: GuiSketchMoveGeomPolicy::Prompt,
        }),
        ..Default::default()
    }
}

fn asks(found: &[GuiShellAction], wanted: Move) -> bool {
    found.contains(&GuiShellAction::SketchMove(wanted))
}

#[test]
fn the_move_window_sends_each_option_and_its_next_step() {
    let mut fixture = DialogFixture::new(moving(GuiSketchMoveStage::Geometry));
    let found = fixture.click_all(WHOLE);
    for wanted in [
        Move::SetOptimizeSingle(true),
        Move::SetCopy(true),
        Move::ChooseBase,
        Move::Done,
    ] {
        assert!(asks(&found, wanted), "{wanted:?} in {found:?}");
    }
}

#[test]
fn each_question_of_the_move_takes_yes_and_no() {
    let mut fixture = DialogFixture::new(moving(GuiSketchMoveStage::ConfirmDimRelax));
    let found = fixture.click_all(WHOLE);
    assert!(asks(&found, Move::RespondDimRelax(true)), "{found:?}");
    assert!(asks(&found, Move::RespondDimRelax(false)), "{found:?}");
    let stage = GuiSketchMoveStage::ConfirmConstraintRemoval;
    fixture.request.commands = moving(stage);
    let found = fixture.click_all(WHOLE);
    assert!(asks(&found, Move::RespondConstraintRemoval(true)));
    assert!(asks(&found, Move::RespondConstraintRemoval(false)));
}

#[test]
fn a_rejected_move_can_only_be_cancelled() {
    for stage in [
        GuiSketchMoveStage::ZeroDisplacement,
        GuiSketchMoveStage::ConstrainedRejection,
    ] {
        let mut fixture = DialogFixture::new(moving(stage));
        assert!(asks(&fixture.click_all(WHOLE), Move::CancelRejection));
    }
}

fn notice(kind: Notice) -> GuiCommandState {
    GuiCommandState {
        constraint_dialog: Some(GuiConstraintDialogState { kind }),
        ..Default::default()
    }
}

#[test]
fn a_constraint_notice_closes_and_can_quiet_its_prompt() {
    let mut fixture = DialogFixture::new(notice(Notice::AlreadyExists));
    fixture.frame(&[], &mut Vec::new());
    fixture.dialogs.constraint.staged_frequency = PromptFrequency::SuppressPermanently;
    let found = fixture.click_all(WHOLE);
    assert!(found.contains(&GuiShellAction::DismissConstraintDialog));
    let prompt = ApplicationPrompt::DuplicateSketchConstraint;
    let quiets = |action: &GuiShellAction| matches!(action, GuiShellAction::SetPromptFrequency { prompt: it, .. } if *it == prompt);
    assert!(found.iter().any(quiets), "{found:?}");
}

#[test]
fn a_notice_without_a_prompt_has_only_cancel() {
    for kind in [
        Notice::FixedOrReference,
        Notice::FailedToCreate,
        Notice::BlockNameUsed,
    ] {
        let mut fixture = DialogFixture::new(notice(kind));
        let found = fixture.click_all(WHOLE);
        let dismiss = |action: &GuiShellAction| *action == GuiShellAction::DismissConstraintDialog;
        assert!(!found.is_empty() && found.iter().all(dismiss), "{found:?}");
    }
}

#[test]
fn a_dimension_notice_names_the_kind_and_accept_makes_it_driven() {
    let over = Notice::OverConstrainedDimension(GuiNoticedDimension::Linear);
    let found = DialogFixture::new(notice(over)).click_all(WHOLE);
    assert!(found.contains(&GuiShellAction::MakeRefusedDimensionDriven));
    let kinds = [
        (over, "Create Linear Dimension"),
        (
            Notice::DimensionExists(GuiNoticedDimension::Radial),
            "Create Radial Dimension",
        ),
        (
            Notice::DimensionExists(GuiNoticedDimension::Angular),
            "Create Angular Dimension",
        ),
        (
            Notice::DimensionExists(GuiNoticedDimension::ArcLength),
            "Create Arc Length Dimension",
        ),
        (
            Notice::DimensionExists(GuiNoticedDimension::Diameter),
            "Create Diameter Dimension",
        ),
        (
            Notice::DimensionStaysDriven,
            "Change Style of Multiple Sketch Objects",
        ),
    ];
    for (kind, title) in kinds {
        assert_eq!(kind.title(), title);
        let dismisses = DialogFixture::new(notice(kind)).click_all(WHOLE);
        assert!(!dismisses.is_empty(), "{title}");
    }
}

#[test]
fn each_question_of_a_drawing_takes_both_answers() {
    let source = GuiDrawingPrompt::SaveSource {
        model: "Bracket".into(),
    };
    let dependent = GuiDrawingPrompt::DependentViews {
        views: vec!["VIEW2".into()],
    };
    for prompt in [source, dependent] {
        let mut fixture = DialogFixture::new(GuiCommandState {
            drawing_prompt: Some(prompt),
            ..Default::default()
        });
        let found = fixture.click_all(WHOLE);
        for answer in [true, false] {
            let wanted = GuiShellAction::AnswerDrawingPrompt(answer);
            assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
        }
    }
}

#[test]
fn the_text_window_inserts_a_value_changes_a_style_and_takes_both_answers() {
    use crate::{GuiRichText, GuiTextEdit, GuiTextEditor};
    let mut fixture = DialogFixture::new(GuiCommandState {
        text_editor: Some(GuiTextEditor {
            text: GuiRichText::plain("Hull "),
            inserted: "<Sheet Number>".into(),
            ..Default::default()
        }),
        ..Default::default()
    });
    let found = fixture.click_all(WHOLE);
    let inserted = GuiTextEdit::Text(GuiRichText::plain("Hull <Sheet Number>"));
    for wanted in [inserted, GuiTextEdit::Accept, GuiTextEdit::Cancel] {
        let wanted = GuiShellAction::EditText(wanted);
        assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
    }
}

#[test]
fn escape_answers_the_text_window_with_cancel() {
    use crate::{GuiKey, GuiRichText, GuiTextEdit, GuiTextEditor};
    let mut fixture = DialogFixture::new(GuiCommandState {
        text_editor: Some(GuiTextEditor {
            text: GuiRichText::plain("Hull"),
            ..Default::default()
        }),
        ..Default::default()
    });
    let mut found = Vec::new();
    for _ in 0..3 {
        fixture.frame(&[], &mut found);
    }
    let press = GuiInputEvent::Key {
        key: GuiKey::Escape,
        pressed: true,
    };
    fixture.frame(&[press], &mut found);
    assert_eq!(found, [GuiShellAction::EditText(GuiTextEdit::Cancel)]);
}

fn section(stage: Stage, manipulation: Manipulation) -> GuiCommandState {
    let mut state = GuiCommandState::default();
    state.section_view.session = Some(GuiSectionViewSession {
        document: 1,
        mode: Mode::Quarter,
        stage,
        active_plane: 0,
        manipulation,
        offset_mm: 2.,
        angle_deg: 30.,
        flipped: false,
        toolbar_anchor: Some([600, 300]),
        rotate_ring: vec![[600, 300], [640, 300], [640, 340]],
    });
    state
}

fn section_actions(state: GuiCommandState) -> Vec<GuiSectionViewAction> {
    let found = DialogFixture::new(state).click_all(WHOLE).into_iter();
    let section = found.filter_map(|action| match action {
        GuiShellAction::SectionView(action) => Some(action),
        _ => None,
    });
    section.collect()
}

#[test]
fn the_section_toolbar_edits_the_first_plane() {
    use GuiSectionViewAction as Action;
    let found = section_actions(section(Stage::EditPlane1, Manipulation::Rotate));
    for wanted in [
        Action::Flip,
        Action::SetManipulationMode(Manipulation::Move),
        Action::SetManipulationMode(Manipulation::Rotate),
        Action::NextPlane,
        Action::Cancel,
    ] {
        assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
    }
    assert!(
        !found.contains(&Action::Accept),
        "a second plane is necessary"
    );
}

#[test]
fn the_section_toolbar_edits_two_planes() {
    use GuiSectionViewAction as Action;
    let found = section_actions(section(Stage::EditTwoPlanes, Manipulation::Move));
    for wanted in [
        Action::SelectPlane(0),
        Action::SelectPlane(1),
        Action::SwitchTwoPlaneMode(Mode::ThreeQuarter),
        Action::Accept,
    ] {
        assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
    }
}

#[test]
fn an_existing_section_view_asks_what_to_do() {
    use GuiSectionViewAction as Action;
    let mut state = GuiCommandState::default();
    state.section_view.existing_prompt_mode = Some(Mode::Half);
    let found = section_actions(state);
    for wanted in [
        Action::PromptEditExisting,
        Action::PromptReplaceExisting,
        Action::PromptCancel,
    ] {
        assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
    }
}

#[test]
fn the_inference_scope_needs_a_selection_for_selected_geometry() {
    let mut state = GuiCommandState {
        sketch_inference_scope: Some(Default::default()),
        ..Default::default()
    };
    let scopes = |state: &GuiCommandState| {
        let mut fixture = DialogFixture::new(state.clone());
        fixture.opens = Some(OperationWindow::InferenceScope);
        let found = fixture.click_all(WHOLE).into_iter();
        let views = found.filter_map(|action| match action {
            GuiShellAction::SetInferenceScope(view) => Some((view.scope, view.entities)),
            _ => None,
        });
        views.collect::<Vec<_>>()
    };
    let found = scopes(&state);
    let command = (INFERENCE_SCOPE_CURRENT_COMMAND, Some(Vec::new()));
    assert!(found.contains(&command), "{found:?}");
    let selected = INFERENCE_SCOPE_SELECTED_GEOMETRY;
    assert!(found.iter().all(|(scope, _)| *scope != selected));
    let entity = (DocumentSketchId(1), SketchLocalEntityId(7));
    state.sketch_selection.entities = vec![entity];
    assert!(scopes(&state).contains(&(selected, Some(vec![7]))));
}

#[path = "marking_menu_tests.rs"]
mod marking_menu_tests;

/// The positions that the Precise Input window gives after a click on each of its controls.
fn precise_points(point: [&'static str; 2]) -> Vec<crate::GuiPrecisePoint> {
    let mut fixture = DialogFixture::new(GuiCommandState {
        active_sketch: Some(DocumentSketchId(1)),
        ..Default::default()
    });
    fixture.opens = Some(OperationWindow::PreciseInput);
    fixture.point = point;
    let found = fixture.click_all(WHOLE).into_iter();
    let points = found.filter_map(|action| match action {
        GuiShellAction::EnterPrecisePoint(point) => Some(point),
        _ => None,
    });
    points.collect()
}

#[test]
fn precise_input_gives_the_typed_position_and_refuses_text() {
    let points = precise_points(["12,5", "30"]);
    assert!(!points.is_empty());
    assert!(precise_points(["12", "wide"]).is_empty());
}

/// The four modes with the inputs of the scenario precise-input-04.
#[test]
fn each_coordinate_mode_gives_its_position() {
    use precise_point::Coordinates as Mode;
    for (mode, typed, expected) in [
        (Mode::Both, [5.0, 6.0], [5.0, 6.0]),
        (Mode::DistanceAndAngle, [10.0, 45.0], [7.071, 7.071]),
        (Mode::XAndAngle, [8.0, 30.0], [8.0, 4.619]),
        (Mode::YAndAngle, [8.0, 60.0], [4.619, 8.0]),
    ] {
        let place = mode.place(typed).expect("a position");
        let gap = (place[0] - expected[0]).hypot(place[1] - expected[1]);
        assert!(
            gap < 0.001,
            "{mode:?}: expected {expected:?}, got {place:?}"
        ); // tol:test
    }
    assert_eq!(Mode::YAndAngle.place([8.0, 0.0]), None, "a flat direction");
    assert_eq!(precise_point::number("inf"), None);
}

#[test]
fn the_visibility_dialog_sends_the_types_that_the_user_changes() {
    let filters = GuiConstraintFilters::default();
    let mut fixture = DialogFixture::new(GuiCommandState {
        constraint_filters: Some(filters),
        ..Default::default()
    });
    let found = fixture.click_all(WHOLE);
    assert!(found.contains(&GuiShellAction::CloseConstraintFilters));
    let sent = found.iter().filter_map(|action| match action {
        GuiShellAction::SetConstraintFilters(sent) => Some(*sent),
        _ => None,
    });
    let sent: Vec<_> = sent.collect();
    assert!(sent.iter().any(|it| *it != filters), "{sent:?}");
}

#[test]
fn the_curvature_sliders_show_a_preview_and_the_applied_look_has_no_apply() {
    let applied = CurvatureCombLook::default();
    let mut fixture = DialogFixture::new(GuiCommandState {
        curvature_settings: Some(applied),
        ..Default::default()
    });
    let changes: Vec<_> = fixture
        .click_all(WHOLE)
        .into_iter()
        .filter_map(|action| match action {
            GuiShellAction::CurvatureSettings(change) => Some(change),
            _ => None,
        })
        .collect();
    let preview = |differs: fn(CurvatureCombLook, CurvatureCombLook) -> bool| {
        changes.iter().any(|change| {
            matches!(change, GuiCurvatureChange::Preview(look) if differs(*look, CurvatureCombLook::default()))
        })
    };
    assert!(
        preview(|look, first| look.density != first.density),
        "{changes:?}"
    );
    assert!(
        preview(|look, first| look.height != first.height),
        "{changes:?}"
    );
    assert!(changes.contains(&GuiCurvatureChange::Cancel));
    assert!(!changes.contains(&GuiCurvatureChange::Apply(applied)));
}

#[path = "sketch_move_tests.rs"]
mod sketch_move_tests;
