// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `GenericPropertyPanel` and `PropertyPanelRenderer`.

use super::{full_test_panel_spec, *};
use oblikovati_command_core::{CustomViewId, PanelValue};
use oblikovati_foundation::{Diagnostic, Severity};

#[test]
fn generic_property_panel_renders_all_controls_validation_and_custom_views() {
    let mut panel = GenericPropertyPanel::default();
    let spec = full_test_panel_spec();
    panel.open(spec);
    assert!(panel.is_open());
    assert_eq!(panel.active_selector(), Some("profiles"));
    assert_eq!(panel.trigger_ok(), Some(PropertyPanelEvent::Ok));
    assert_eq!(panel.trigger_apply(), Some(PropertyPanelEvent::Apply));

    assert!(
        panel
            .edit_field("label", PanelValue::Text(String::new()))
            .is_some()
    );
    assert!(
        panel.trigger_ok().is_none(),
        "empty required text field must block OK via spec.validate()"
    );
    assert!(
        panel
            .edit_field("label", PanelValue::Text("Boss1".into()))
            .is_some()
    );
    assert!(
        panel
            .edit_field("profiles", PanelValue::Selection(vec!["P1".into()]))
            .is_some()
    );
    assert!(
        panel
            .edit_field("unknown", PanelValue::Toggle(true))
            .is_none()
    );

    panel.push_diagnostic(Diagnostic::new(
        Severity::Warning,
        "W1",
        "Check draft angle",
    ));
    let updated = panel.active_spec().unwrap().clone();
    panel.update_spec(updated);

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut custom_seen = Vec::new();
    let mut events = Vec::new();
    {
        let ui = ctx.frame();
        let mut drawer = |_ui: &imgui::Ui, id: &CustomViewId| custom_seen.push(id.0.clone());
        panel.draw(ui, Some(&mut drawer), &mut events);
    }
    let _ = ctx.render();
    assert_eq!(custom_seen, ["sketch.rich_text"]);

    assert_eq!(panel.trigger_cancel(), Some(PropertyPanelEvent::Cancel));
    assert!(!panel.is_open());
}

/// The Section View panel was longer than its window, and OK was below the lower border.
#[test]
fn the_buttons_of_a_long_panel_stay_in_its_window() {
    let mut spec = full_test_panel_spec();
    let section = spec.sections[0].clone();
    spec.sections = vec![section; 20];
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut widgets = Vec::new();
    for _ in 0..2 {
        let guard = crate::accessibility::begin_frame_capture();
        panel.draw(ctx.frame(), None, &mut Vec::new());
        widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        let _ = ctx.render();
    }
    let bounds = |label: &str| {
        let widget = widgets.iter().find(|widget| widget.label == label);
        widget
            .unwrap_or_else(|| panic!("{label}: {widgets:?}"))
            .bounds
    };
    let [_, top, _, end] = bounds("Extrude");
    for button in ["OK", "Apply", "Cancel"] {
        let [_, y, _, below] = bounds(button);
        assert!(
            y > top && below < end,
            "{button} to {below}, window to {end}"
        );
    }
}

/// A caption alone does not tell a screen reader what a field holds.
#[test]
fn the_fields_of_a_panel_tell_their_values() {
    let mut panel = GenericPropertyPanel::default();
    panel.open(full_test_panel_spec());
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut widgets = Vec::new();
    for _ in 0..2 {
        let guard = crate::accessibility::begin_frame_capture();
        panel.draw(ctx.frame(), None, &mut Vec::new());
        widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        let _ = ctx.render();
    }
    for (label, value) in [
        ("Profiles", "1/4"),
        ("Distance", "25 mm"),
        ("Direction", "Positive"),
    ] {
        let widget = widgets.iter().find(|widget| widget.label == label);
        let shown = widget.and_then(|widget| widget.value.as_deref());
        assert_eq!(shown, Some(value), "{label}: {widgets:?}");
    }
}

type Widgets = Vec<crate::GuiAccessibleWidget>;

pub(super) fn draw_once(panel: &mut GenericPropertyPanel, ctx: &mut imgui::Context) -> Widgets {
    draw_into(panel, ctx, &mut Vec::new())
}

fn draw_into(
    panel: &mut GenericPropertyPanel,
    ctx: &mut imgui::Context,
    events: &mut Vec<PropertyPanelEvent>,
) -> Widgets {
    let guard = crate::accessibility::begin_frame_capture();
    panel.draw(ctx.frame(), None, events);
    let widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
    let _ = ctx.render();
    widgets
}

/// Draw two frames, and give the events of the panel.
pub(super) fn events_of_frames(
    panel: &mut GenericPropertyPanel,
    ctx: &mut imgui::Context,
) -> Vec<PropertyPanelEvent> {
    let mut events = Vec::new();
    for _ in 0..2 {
        draw_into(panel, ctx, &mut events);
    }
    events
}

/// Click the widget `label`, and give the widgets of the window after the click.
pub(super) fn click(
    panel: &mut GenericPropertyPanel,
    ctx: &mut imgui::Context,
    label: &str,
) -> Widgets {
    click_events(panel, ctx, label);
    draw_once(panel, ctx)
}

/// Click the widget `label`, and give the events of the panel.
pub(super) fn click_events(
    panel: &mut GenericPropertyPanel,
    ctx: &mut imgui::Context,
    label: &str,
) -> Vec<PropertyPanelEvent> {
    let mut events = Vec::new();
    draw_once(panel, ctx);
    let widgets = draw_once(panel, ctx);
    let found = widgets.iter().find(|widget| widget.label == label);
    let [x, y, _, _] = found
        .unwrap_or_else(|| panic!("{label}: {widgets:?}"))
        .bounds;
    ctx.io_mut().mouse_pos = [x + 4., y + 4.];
    for down in [false, true, false, false] {
        ctx.io_mut().mouse_down[0] = down;
        draw_into(panel, ctx, &mut events);
    }
    events
}

pub(super) fn small_context() -> crate::test_context::TestContext {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    ctx
}

/// The rows of an open list had no accessible name, thus only the mouse could find them.
#[test]
fn the_rows_of_an_open_list_have_names_and_can_be_selected() {
    let mut panel = GenericPropertyPanel::default();
    panel.open(full_test_panel_spec());
    let mut ctx = small_context();
    let open = click(&mut panel, &mut ctx, "Direction");
    let row = open.iter().find(|widget| widget.label == "Symmetric");
    assert!(row.is_some(), "no row in {open:?}");
    let after = click(&mut panel, &mut ctx, "Symmetric");
    let list = after.iter().find(|widget| widget.label == "Direction");
    let shown = list.and_then(|widget| widget.value.as_deref());
    assert_eq!(shown, Some("Symmetric"), "{after:?}");
}

#[test]
fn a_feature_panel_has_a_box_that_hides_its_preview() {
    let mut panel = GenericPropertyPanel::default();
    panel.open(full_test_panel_spec());
    let mut ctx = small_context();
    let plain = draw_once(&mut panel, &mut ctx);
    assert!(plain.iter().all(|widget| widget.label != "Preview"));
    assert!(!panel.shows_preview(), "only a feature has a preview");
    panel.offer_preview();
    assert!(panel.shows_preview());
    click(&mut panel, &mut ctx, "Preview");
    assert!(!panel.shows_preview());
    panel.open(full_test_panel_spec());
    assert!(
        !panel.shows_preview(),
        "a new panel starts without a preview"
    );
}

#[test]
fn a_selection_field_with_items_has_a_button_that_clears_it() {
    let mut panel = GenericPropertyPanel::default();
    panel.open(full_test_panel_spec());
    let mut ctx = small_context();
    let two = PanelValue::Selection(vec!["P1".into(), "P2".into()]);
    panel.edit_field("profiles", two);
    let after = click(&mut panel, &mut ctx, "Clear Profiles");
    let field = after.iter().find(|widget| widget.label == "Profiles");
    let shown = field.and_then(|widget| widget.value.as_deref());
    assert_eq!(shown, Some("0/4"), "{after:?}");
    assert!(after.iter().all(|widget| widget.label != "Clear Profiles"));
}

/// The value of a cell was its name, thus a screen reader did not tell the column of a cell.
#[test]
fn a_cell_of_a_table_has_the_title_of_its_column_as_its_name() {
    let own = PanelControlSpec::TextInput {
        id: "cell/1/0".into(),
        label: "d0".into(),
        value: "8 mm".into(),
        required: false,
    };
    let state = PanelControlSpec::EnumChoice {
        id: "cell/1/1".into(),
        label: "Fillet1".into(),
        options: vec!["Compute".into(), "Suppress".into()],
        selected: "Compute".into(),
        radio: false,
    };
    let mut spec = full_test_panel_spec();
    spec.sections[0].controls = vec![PanelControlSpec::Table {
        id: "table".into(),
        columns: vec!["d0".into(), "Fillet1".into()],
        rows: vec![("row/1".into(), vec![own, state])],
        row_actions: Vec::new(),
    }];
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    let mut ctx = small_context();
    draw_once(&mut panel, &mut ctx);
    let widgets = draw_once(&mut panel, &mut ctx);
    for (title, value) in [("d0", "8 mm"), ("Fillet1", "Compute")] {
        let cell = widgets.iter().find(|widget| widget.label == title);
        let shown = cell.and_then(|widget| widget.value.as_deref());
        assert_eq!(shown, Some(value), "{title}: {widgets:?}");
    }
}

/// The rows of the list of moves have no fields; a click on a row opens it for a change (#4432).
#[test]
fn a_row_of_notes_is_a_list_entry_that_a_click_opens() {
    let note = PanelControlSpec::Note {
        id: "moves/0/0".into(),
        text: "FreeDrag".into(),
    };
    let mut spec = full_test_panel_spec();
    spec.sections[0].controls = vec![PanelControlSpec::Table {
        id: "moves".into(),
        columns: vec!["Move".into()],
        rows: vec![("moves/0".into(), vec![note])],
        row_actions: vec!["Edit".into(), "Remove".into()],
    }];
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    let mut ctx = small_context();
    let events = click_events(&mut panel, &mut ctx, "FreeDrag");
    let opened = PropertyPanelEvent::FieldChanged {
        field_id: "moves/0".into(),
        value: PanelValue::Choice("Edit".into()),
    };
    assert_eq!(events, [opened]);
}

/// One frame of a window with a long list of fields. The result is the scroll position.
fn scrolled_frame(ctx: &mut imgui::Context, is_open: bool, scroll_to: Option<f32>) -> f32 {
    let mut position = 0.0;
    let ui = ctx.frame();
    if is_open {
        let window = ui
            .window("Panel")
            .size([200., 200.], imgui::Condition::Always);
        window.build(|| {
            crate::widget_abi::scrolling_fields(ui, c"##fields", 20., || {
                scroll_to.into_iter().for_each(|to| ui.set_scroll_y(to));
                position = ui.scroll_y();
                ui.dummy([10., 2000.]);
            });
        });
    }
    let _ = ctx.render();
    position
}

#[test]
fn a_panel_that_opens_again_shows_its_first_fields() {
    let mut ctx = small_context();
    for scroll_to in [None, None, Some(300.)] {
        scrolled_frame(&mut ctx, true, scroll_to);
    }
    assert_eq!(scrolled_frame(&mut ctx, true, None), 300.0);
    scrolled_frame(&mut ctx, false, None);
    scrolled_frame(&mut ctx, true, None);
    assert_eq!(scrolled_frame(&mut ctx, true, None), 0.0);
}

/// The scenarios accept a pattern with Enter in the field of its count (#4432).
#[test]
fn enter_in_a_field_accepts_only_a_panel_that_can_be_accepted() {
    for can_ok in [true, false] {
        let mut spec = full_test_panel_spec();
        spec.actions.can_ok = can_ok;
        let mut panel = GenericPropertyPanel::default();
        panel.open(spec);
        let mut ctx = small_context();
        click_events(&mut panel, &mut ctx, "Distance");
        ctx.io_mut().add_input_character('7');
        let mut events = Vec::new();
        draw_into(&mut panel, &mut ctx, &mut events);
        for down in [true, false] {
            ctx.io_mut().add_key_event(imgui::Key::Enter, down);
            draw_into(&mut panel, &mut ctx, &mut events);
        }
        let is_change = |event: &PropertyPanelEvent| matches!(event, PropertyPanelEvent::FieldChanged { field_id, .. } if field_id == "distance");
        assert!(is_change(&events[0]), "{events:?}");
        let confirms = events[1..] == [PropertyPanelEvent::Confirm];
        assert_eq!(confirms, can_ok, "{events:?}");
    }
}

#[test]
fn a_long_label_makes_the_field_smaller_and_not_the_button_invisible() {
    use crate::declarative::property_panel::fitted_width;
    assert_eq!(
        fitted_width(300.0, 90.0),
        160.0,
        "a short label keeps the usual width"
    );
    assert_eq!(fitted_width(300.0, 180.0), 120.0);
    assert_eq!(fitted_width(120.0, 180.0), 64.0, "a value stays readable");
}

/// The user must see which field has the value that stops OK.
#[test]
fn a_refused_field_has_red_text() {
    let mut spec = full_test_panel_spec();
    let quantity = spec.sections.iter().flat_map(|section| &section.controls);
    let quantity = quantity.filter(|c| matches!(c, PanelControlSpec::QuantityInput { .. }));
    let id = quantity.map(|c| c.id().to_owned()).next().expect("a size");
    assert_eq!(red_vertices(&spec), 0);
    // The command gives the reason elsewhere, thus only the field can be red here.
    spec.refused_fields.insert(id);
    assert!(red_vertices(&spec) > 0);
}

fn red_vertices(spec: &PropertyPanelSpec) -> usize {
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec.clone());
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let ui = ctx.frame();
    let red = crate::theme::error_accent(ui).map(|part| (part * 255.).round() as u8);
    panel.draw(ui, None, &mut Vec::new());
    let lists: Vec<_> = ctx.render().draw_lists().collect();
    let vertices = lists.iter().flat_map(|list| list.vtx_buffer());
    vertices.filter(|vertex| vertex.col == red).count()
}

/// Each tool starts without a selection, thus its first message is a hint and not a red fault.
#[test]
fn a_selection_that_is_not_made_yet_is_a_hint() {
    use crate::declarative::property_panel::diagnostics::diagnostic_color;
    let mut spec = full_test_panel_spec();
    let controls = spec.sections.iter_mut().flat_map(|part| &mut part.controls);
    for control in controls {
        if let PanelControlSpec::Selector { selected_count, .. } = control {
            *selected_count = 0;
        }
    }
    let missing = spec.validate();
    assert_eq!(diagnostic_color(&missing[0]), None);
    let fault = Diagnostic::new(Severity::Error, "P002", "bad value");
    assert!(diagnostic_color(&fault).is_some());
}

#[test]
fn non_paged_property_panel_draws_properties_tab_and_title() {
    let mut panel = GenericPropertyPanel::default();
    panel.open(PropertyPanelSpec::new("Create.Extrude", "Extrude"));
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    {
        let ui = ctx.frame();
        panel.draw(ui, None, &mut Vec::new());
    }
    let _ = ctx.render();
    let capture = crate::accessibility::begin_frame_capture();
    {
        let ui = ctx.frame();
        panel.draw(ui, None, &mut Vec::new());
    }
    let widgets = crate::accessibility::finish_frame_capture(capture, [1.0, 1.0]);
    assert!(
        widgets
            .iter()
            .any(|w| w.role == crate::GuiAccessibleRole::Tab && w.label == "Properties"),
        "expected Properties tab in {widgets:?}"
    );
    assert!(
        widgets
            .iter()
            .any(|w| w.role == crate::GuiAccessibleRole::StaticText && w.label == "Extrude"),
        "expected command title below Properties tab in {widgets:?}"
    );
}
