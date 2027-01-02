// SPDX-License-Identifier: GPL-2.0-only
//! The toolbar and the triad of 3D Transform, as the window draws them (#4430).

use super::super::browser_rows_tests::Probe;
use crate::declarative::sketch3d_panels::transform_bar::{
    GuiTransformBar, GuiTransformField, GuiTransformHandle,
};
use crate::{
    DeclarativeGuiEvent, GuiCommandState, GuiInputEvent, GuiPointerButton, PropertyPanelEvent,
};
use oblikovati_command_core::PanelValue;

fn probe(bar: GuiTransformBar) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(1),
        spatial_transform: Some(bar),
        ..Default::default()
    })
}

fn at_geometry() -> GuiTransformBar {
    GuiTransformBar {
        mode: "All",
        space: "World",
        center: Some([600, 500]),
        handles: vec![GuiTransformHandle {
            name: "Move X",
            path: vec![[600, 500], [680, 500]],
            grip: [680, 500],
            color: [1.0; 4],
            active: true,
        }],
        fields: vec![GuiTransformField {
            id: "moveX",
            label: "X:",
            name: "X",
            text: "0.0".into(),
        }],
        tip: Some("Drag to move"),
        ..Default::default()
    }
}

/// Click a control and give the answers of the toolbar.
fn click(probe: &mut Probe, label: &str) -> Vec<PropertyPanelEvent> {
    let [left, top, right, bottom] = probe.find(label).bounds;
    let at = [f32::midpoint(left, right), f32::midpoint(top, bottom)];
    let button = GuiPointerButton::Left;
    let press = |pressed| GuiInputEvent::PointerButton { button, pressed };
    let inputs = [GuiInputEvent::PointerMoved(at), press(true), press(false)];
    let outputs = inputs.map(|input| probe.frame(vec![input]).declarative_events);
    let answers = outputs
        .into_iter()
        .flatten()
        .filter_map(|event| match event {
            DeclarativeGuiEvent::PropertyPanel(answer) => Some(answer),
            _ => None,
        });
    answers.collect()
}

fn change(field: &str, value: PanelValue) -> PropertyPanelEvent {
    let field_id = field.to_owned();
    PropertyPanelEvent::FieldChanged { field_id, value }
}

#[test]
fn without_geometry_the_toolbar_has_no_triad_and_only_cancel_works() {
    let _lease = crate::test_context::acquire();
    let mut probe = probe(GuiTransformBar {
        center: None,
        handles: Vec::new(),
        fields: Vec::new(),
        ..at_geometry()
    });
    for (name, enabled) in [
        ("Locate", false),
        ("Orient", false),
        ("OK", false),
        ("Cancel", true),
    ] {
        assert_eq!(probe.find(name).enabled, enabled, "{name}");
    }
    assert!(!probe.labels().contains(&"Transform Triad".to_owned()));
    assert_eq!(click(&mut probe, "Locate"), []);
    assert_eq!(click(&mut probe, "Cancel"), [PropertyPanelEvent::Cancel]);
}

#[test]
fn the_controls_give_their_answers() {
    let _lease = crate::test_context::acquire();
    let mut probe = probe(at_geometry());
    let on = PanelValue::Toggle(true);
    assert_eq!(click(&mut probe, "Locate"), [change("locate", on.clone())]);
    assert_eq!(click(&mut probe, "Orient"), [change("orient", on)]);
    assert_eq!(click(&mut probe, "OK"), [PropertyPanelEvent::Ok]);
    assert_eq!(click(&mut probe, "Mode"), []);
    let rotation = PanelValue::Choice("Rotation".into());
    assert_eq!(click(&mut probe, "Rotation"), [change("mode", rotation)]);
}

#[test]
fn the_triad_and_its_field_are_at_the_geometry() {
    let _lease = crate::test_context::acquire();
    let mut probe = probe(at_geometry());
    let center = |[left, top, right, bottom]: [f32; 4]| {
        [f32::midpoint(left, right), f32::midpoint(top, bottom)]
    };
    assert_eq!(center(probe.find("Transform Triad").bounds), [600.0, 500.0]);
    assert_eq!(center(probe.find("Move X").bounds), [680.0, 500.0]);
    assert_eq!(probe.find("X").value.as_deref(), Some("0.0"));
    // The tip is at the pointer.
    probe.frame(vec![GuiInputEvent::PointerMoved([680.0, 500.0])]);
    assert!(probe.labels().contains(&"Drag to move".to_owned()));
}

/// A grounded work point has its values and its answers in the panel (#4432).
#[test]
fn a_command_with_a_panel_has_only_the_triad_in_the_view() {
    let _lease = crate::test_context::acquire();
    let mut probe = probe(GuiTransformBar {
        fields: Vec::new(),
        in_panel: true,
        ..at_geometry()
    });
    let shown = probe.frame(Vec::new()).accessible_widgets;
    let has = |name: &str| shown.iter().any(|it| it.label == name);
    assert!(has("Move X") && has("Transform Triad"), "{shown:?}");
    assert!(!has("Locate") && !has("Cancel"), "{shown:?}");
}
