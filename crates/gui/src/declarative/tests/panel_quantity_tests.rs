// SPDX-License-Identifier: GPL-2.0-only
//! The place that a quantity field tells is its box, without the label after it (#4405).

use super::{
    panel_tests::{draw_once, events_of_frames, small_context},
    *,
};
use oblikovati_command_core::PanelValue;

fn quantity(id: &str, label: &str, dimension: Dimension, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expression.into(),
        parameter_menu: true,
    }
}

fn panel_of(controls: Vec<PanelControlSpec>) -> GenericPropertyPanel {
    let mut spec = PropertyPanelSpec::new("Surface.EditMesh", "Edit Mesh");
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: "Edit Mesh".into(),
        collapsed: false,
        controls,
    });
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    panel
}

/// Click the middle of the field `label`, and type a 7. Gives the changed fields.
fn type_in_the_middle(panel: &mut GenericPropertyPanel, label: &str) -> Vec<PropertyPanelEvent> {
    let mut ctx = small_context();
    draw_once(panel, &mut ctx);
    let widgets = draw_once(panel, &mut ctx);
    let is_field = |it: &&crate::GuiAccessibleWidget| {
        it.role == crate::GuiAccessibleRole::TextInput && it.label == label
    };
    let field = widgets.iter().find(is_field);
    let [left, top, right, bottom] = field.unwrap_or_else(|| panic!("{widgets:?}")).bounds;
    ctx.io_mut().mouse_pos = [(left + right) / 2.0, (top + bottom) / 2.0];
    for down in [false, true, false, false] {
        ctx.io_mut().mouse_down[0] = down;
        draw_once(panel, &mut ctx);
    }
    ctx.io_mut().add_input_character('7');
    events_of_frames(panel, &mut ctx)
}

/// The middle of the box and its label was on the label "Smoothing Passes", because the arrows of
/// a count make the box small. A click there did not start the text, and the user typed nothing.
#[test]
fn a_click_on_the_middle_of_a_field_starts_its_text() {
    for (label, dimension, value) in [
        ("Smoothing Passes", Dimension::Unitless, "3"),
        ("A Count With A Very Long Label", Dimension::Unitless, "3"),
        (
            "A Distance With A Very Long Label",
            Dimension::Length,
            "1 cm",
        ),
        ("Sides", Dimension::Unitless, "3"),
        ("X", Dimension::Length, "1 cm"),
    ] {
        let mut panel = panel_of(vec![quantity("field", label, dimension, value)]);
        let changed = PropertyPanelEvent::FieldChanged {
            field_id: "field".into(),
            value: PanelValue::Expression("7".into()),
        };
        assert_eq!(type_in_the_middle(&mut panel, label), [changed], "{label}");
    }
}
