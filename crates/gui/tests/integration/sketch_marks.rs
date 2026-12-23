// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_foundation::{
    DocumentSketchId, SketchConstraintId, SketchLocalEntityId as SketchEntityId,
};
use oblikovati_gui::{
    GuiAuthoringContext, GuiCommandState, GuiConstraintGlyph, GuiDimensionEdit, GuiDimensionLabel,
    GuiDimensionLabelRole, GuiFrameEngine, GuiFrameRequest,
};

static GUI_CONTEXT: std::sync::Mutex<()> = std::sync::Mutex::new(());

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
        assert!(left < 610. && right > 610. && top < 410. && bottom > 410.);
        assert_eq!((mark.sketch, mark.dimension), (3, false));
    }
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
        line: None,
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
    assert!(widgets.any(|widget| widget.bounds == mark.bounds));
}
