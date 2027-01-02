// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_foundation::{
    DocumentSketchId, SketchConstraintId, SketchLocalEntityId as SketchEntityId,
};
use oblikovati_gui::{
    GuiAuthoringContext, GuiCommandState, GuiConstraintGlyph, GuiDimensionEdit, GuiDimensionLabel,
    GuiDimensionLabelRole, GuiFrameEngine, GuiFrameRequest, GuiInputEvent, GuiMeasureChoice,
    GuiMeasurePanel, GuiPickCueChoice, GuiPointerButton, GuiShellAction, GuiSketchPickCue,
};

pub(crate) static GUI_CONTEXT: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn request() -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1280, 720],
        events: Vec::new(),
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1., 1.],
        commands: GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Sketch,
            constraint_glyphs: vec![GuiConstraintGlyph {
                sketch: DocumentSketchId(3),
                constraint: SketchConstraintId(4),
                related: vec![SketchEntityId(5), SketchEntityId(6)],
                pixel: [600, 400],
                text: "//".into(),
                selected: false,
                hovered: false,
            }],
            ..Default::default()
        },
    }
}

#[test]
fn the_frame_tells_where_each_relation_mark_is() {
    let _guard = GUI_CONTEXT.lock().unwrap();
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = request();
    let mut second = request.commands.constraint_glyphs[0].clone();
    second.constraint = SketchConstraintId(9);
    second.selected = true;
    second.hovered = true;
    request.commands.constraint_glyphs.push(second);
    let marks = engine.frame(&request).unwrap().sketch_marks;
    let numbers: Vec<_> = marks.iter().map(|mark| mark.constraint).collect();
    assert_eq!(numbers, [4, 9]);
    for mark in &marks {
        let [left, top, right, bottom] = mark.bounds;
        assert!(left > 600. && top > 400., "beside its point: {mark:?}");
        assert!(right > left && top < 410. && bottom > 410.);
        assert_eq!((mark.sketch, mark.dimension), (3, false));
    }
    let [first, second] = [marks[0].bounds, marks[1].bounds];
    assert!(first[0] < 610. && first[2] > 610., "{first:?}");
    let side_by_side = second[0] > first[2] && second[0] < first[2] + 5.;
    assert!(side_by_side, "marks of one place: {first:?}, {second:?}");
    request.framebuffer_scale = [2., 2.];
    let scaled = engine.frame(&request).unwrap().sketch_marks[0].bounds;
    assert!(scaled[2] - scaled[0] > marks[0].bounds[2] - marks[0].bounds[0]);
}

#[test]
fn only_a_label_with_an_editor_is_a_mark() {
    let _guard = GUI_CONTEXT.lock().unwrap();
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = request();
    request.commands.constraint_glyphs.clear();
    let label = |pixel: [i32; 2], edit: Option<GuiDimensionEdit>| GuiDimensionLabel {
        pixel,
        placed: false,
        line: None,
        bend: Vec::new(),
        witnesses: None,
        unit: Some("mm".into()),
        text: "40".into(),
        basic_box: false,
        role: GuiDimensionLabelRole::Driving,
        edit,
    };
    let edit = GuiDimensionEdit {
        sketch: 3,
        constraint: 7,
        name: "d0".into(),
        expression: "40 mm".into(),
        driven: false,
    };
    request.commands.dimension_labels =
        vec![label([600, 300], None), label([600, 500], Some(edit))];
    let output = engine.frame(&request).unwrap();
    assert_eq!(output.sketch_marks.len(), 1);
    let mark = output.sketch_marks[0];
    assert_eq!((mark.constraint, mark.dimension), (7, true));
    let mut widgets = output.accessible_widgets.iter();
    let shown = widgets.find(|widget| widget.bounds == mark.bounds);
    let shown = shown.expect("the label is a widget");
    assert_eq!((shown.label.as_str(), shown.checked), ("40", Some(false)));
    assert_eq!(shown.value.as_deref(), Some("40 mm"));
    request.commands.selected_sketch_dimensions = vec![(3, 7)];
    let output = engine.frame(&request).unwrap();
    let states = output.accessible_widgets.iter();
    let states = states.filter(|widget| widget.label == "40");
    let states: Vec<_> = states.map(|widget| widget.checked).collect();
    assert_eq!(
        states,
        [None, Some(true)],
        "only an editable label is selectable"
    );
}

#[test]
fn a_screen_reader_gets_the_name_and_the_state_of_each_relation_mark() {
    let _guard = GUI_CONTEXT.lock().unwrap();
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = request();
    let mut level = request.commands.constraint_glyphs[0].clone();
    level.text = "H".into();
    level.pixel = [300, 500];
    level.selected = true;
    request.commands.constraint_glyphs.push(level);
    let output = engine.frame(&request).unwrap();
    let widgets = output.accessible_widgets.iter();
    let marks = widgets.filter(|widget| widget.label.ends_with(" constraint"));
    let marks: Vec<_> = marks
        .map(|widget| (widget.label.as_str(), widget.checked, widget.bounds))
        .collect();
    let bounds: Vec<_> = output.sketch_marks.iter().map(|mark| mark.bounds).collect();
    assert_eq!(
        marks,
        [
            ("Parallel constraint", Some(false), bounds[0]),
            ("Horizontal constraint", Some(true), bounds[1]),
        ]
    );
}

fn cue(list_open: bool) -> GuiSketchPickCue {
    GuiSketchPickCue {
        pixel: [600, 400],
        candidates: vec!["1. Point (Sketch1)".into(), "2. Curve (Sketch1)".into()],
        active: 1,
        list_open,
    }
}

pub(crate) fn click(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    name: &str,
) -> Vec<GuiShellAction> {
    engine.frame(request).unwrap();
    let shown = engine.frame(request).unwrap().accessible_widgets;
    let row = shown.iter().find(|widget| widget.label == name);
    let [left, top, right, bottom] = row.expect(name).bounds;
    let position = [(left + right) / 2.0, (top + bottom) / 2.0];
    let mut actions = Vec::new();
    for pressed in [None, Some(true), Some(false)] {
        request.events = vec![GuiInputEvent::PointerMoved(position)];
        let button = GuiPointerButton::Left;
        request
            .events
            .extend(pressed.map(|pressed| GuiInputEvent::PointerButton { button, pressed }));
        actions.extend(engine.frame(request).unwrap().actions);
    }
    actions
}

#[test]
fn the_pick_cue_opens_its_list_and_gives_the_chosen_candidate() {
    let _guard = GUI_CONTEXT.lock().unwrap();
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = request();
    request.commands.sketch_pick_cue = Some(cue(false));
    let opened = click(&mut engine, &mut request, "2. Curve (Sketch1)");
    let action = GuiShellAction::SketchPickCue;
    assert_eq!(opened, [action(GuiPickCueChoice::ShowList(true))]);
    request.commands.sketch_pick_cue = Some(cue(true));
    let chosen = click(&mut engine, &mut request, "1. Point (Sketch1)");
    assert_eq!(chosen, [action(GuiPickCueChoice::Choose(0))]);
    let closed = click(&mut engine, &mut request, "Close candidates");
    assert_eq!(closed, [action(GuiPickCueChoice::ShowList(false))]);
}

#[test]
fn the_measure_panel_shows_its_report_and_gives_its_buttons() {
    let _guard = GUI_CONTEXT.lock().unwrap();
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = request();
    let mut shown = |request: &GuiFrameRequest| -> Vec<String> {
        engine.frame(request).unwrap();
        let widgets = engine.frame(request).unwrap().accessible_widgets;
        widgets.into_iter().map(|widget| widget.label).collect()
    };
    request.commands.measure_panel = Some(GuiMeasurePanel::default());
    assert!(shown(&request).contains(&"Select a point or a curve.".into()));
    let on_model = GuiMeasurePanel {
        on_model: true,
        ..GuiMeasurePanel::default()
    };
    request.commands.measure_panel = Some(on_model);
    assert!(shown(&request).contains(&"Select a face, an edge, or a curve.".into()));
    let rows = vec!["Selection 1: Curve".into(), "Length 8.000 mm".into()];
    request.commands.measure_panel = Some(GuiMeasurePanel {
        rows,
        on_model: false,
    });
    let texts = shown(&request);
    assert!(texts.contains(&"Length 8.000 mm".into()), "{texts:?}");
    for (name, choice) in [
        ("Clear Selections", GuiMeasureChoice::ClearSelections),
        ("Done", GuiMeasureChoice::Done),
    ] {
        let given = click(&mut engine, &mut request, name);
        assert_eq!(given, [GuiShellAction::Measure(choice)]);
    }
}
