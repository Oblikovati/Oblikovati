// SPDX-License-Identifier: GPL-2.0-only
//! Tab contents for the Material Editor: Identity, Appearance, and Physical properties.

use super::material_editor::disabled_button;
use super::material_types::{
    GuiMaterial, GuiMaterialAppearance, GuiMaterialBehavior, GuiMaterialPhysics, MATERIAL_TYPES,
};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::record_last_value;
use crate::widget_abi::{button, scroll_region};
use imgui::Ui;

/// The host gives a thermal expansion in micrometers for each meter and degree (#4429).
pub(super) const EXPANSION_UNIT: &str = "µm/(m*C)";
const APPEARANCE_NOTE: &str = "The Appearance Editor changes these values.";

pub(super) fn draw_identity(
    ui: &Ui,
    draft: &mut GuiMaterial,
    comments_expanded: &mut bool,
    footer: f32,
) {
    let height = (ui.content_region_avail()[1] - footer).max(120.);
    let region = scroll_region(ui, "##mat-identity-scroll", [0., height]);
    if region.visible {
        draw_identity_basic(ui, draft, comments_expanded);
        draw_identity_product(ui, draft);
        draw_identity_annotation(ui, draft);
    }
}

fn draw_identity_basic(ui: &Ui, draft: &mut GuiMaterial, comments_expanded: &mut bool) {
    text_row(ui, "Name", "##mat-name", &mut draft.name);
    text_row(ui, "Description", "##mat-desc", &mut draft.description);
    type_dropdown(ui, &mut draft.material_type);
    comments_field(ui, &mut draft.comments, comments_expanded);
    text_row(ui, "Keywords", "##mat-keywords", &mut draft.keywords);
}

fn draw_identity_product(ui: &Ui, draft: &mut GuiMaterial) {
    ui.separator();
    ui.plain_text("Product Information");
    text_row(ui, "Manufacturer", "##mat-mfr", &mut draft.manufacturer);
    text_row(ui, "Model", "##mat-model", &mut draft.model);
    text_row(ui, "Cost", "##mat-cost", &mut draft.cost);
    text_row(ui, "URL", "##mat-url", &mut draft.url);
}

fn draw_identity_annotation(ui: &Ui, draft: &mut GuiMaterial) {
    ui.separator();
    ui.plain_text("Annotation");
    text_row(ui, "Keynote", "##mat-keynote", &mut draft.keynote);
    text_row(ui, "Mark", "##mat-mark", &mut draft.mark);
}

fn text_row(ui: &Ui, label: &str, id: &str, value: &mut String) {
    ui.plain_text(label);
    ui.same_line_with_pos(120.);
    ui.set_next_item_width(-1.);
    ui.input_text(id, value).build();
    ui.tell_field(label, value);
}

fn type_dropdown(ui: &Ui, current: &mut String) {
    ui.plain_text("Type");
    ui.same_line_with_pos(120.);
    ui.set_next_item_width(-1.);
    let combo = ui
        .drop_list("Type", current.as_str())
        .flags(imgui::ComboBoxFlags::HEIGHT_LARGEST);
    if let Some(_list) = combo.open() {
        pick_choice(ui, &MATERIAL_TYPES, current);
    }
}

fn pick_choice(ui: &Ui, choices: &[&str], current: &mut String) {
    for kind in choices {
        if ui
            .choice_row_config(kind)
            .selected(*current == *kind)
            .build()
        {
            *current = (*kind).to_owned();
        }
    }
}

fn comments_field(ui: &Ui, comments: &mut String, expanded: &mut bool) {
    ui.plain_text("Comments");
    ui.same_line_with_pos(120.);
    let width = ui.content_region_avail()[0].max(160.);
    if *expanded {
        ui.input_text_multiline("##mat-comments", comments, [width, 64.])
            .build();
    } else {
        ui.set_next_item_width(-1.);
        ui.input_text("##mat-comments", comments).build();
    }
    ui.tell_field("Comments", comments);
    *expanded = ui.is_item_active() || ui.is_item_focused();
}

/// The look of the material. A material names its appearance, and the Appearance Editor changes
/// that appearance; thus no control of this tab takes a change.
pub(super) fn draw_appearance(ui: &Ui, look: &GuiMaterialAppearance, footer: f32) {
    let height = (ui.content_region_avail()[1] - footer).max(120.);
    let region = scroll_region(ui, "##mat-appearance-scroll", [0., height]);
    if region.visible {
        draw_preview_header(ui, look);
        ui.separator();
        ui.muted_text(APPEARANCE_NOTE);
        draw_generic_appearance(ui, look);
        draw_effects(ui, look);
    }
}

fn draw_generic_appearance(ui: &Ui, look: &GuiMaterialAppearance) {
    let node = ui.tree_node_config("Generic").default_open(true).push();
    crate::accessibility::record_tree_item(ui, "Generic", true);
    if let Some(_generic) = node {
        value_row(ui, "Color", &look.color);
        value_row(ui, "Image", &look.image);
        value_row(ui, "Image Fade", &format!("{:.2} %", look.image_fade));
        value_row(ui, "Glossiness", &format!("{:.2}", look.glossiness));
        value_row(ui, "Highlights", &look.highlights);
    }
}

fn draw_effects(ui: &Ui, look: &GuiMaterialAppearance) {
    let effects = [
        ("Reflectivity", look.reflectivity_enabled),
        ("Transparency", look.transparency_enabled),
        ("Cutouts", look.cutouts_enabled),
        ("Self Illumination", look.self_illumination_enabled),
        ("Bump", look.bump_enabled),
        ("Tint", look.tint_enabled),
    ];
    for (label, is_on) in effects {
        effect_section(ui, label, is_on);
    }
}

fn effect_section(ui: &Ui, label: &str, mut is_on: bool) {
    {
        let _disabled = ui.begin_disabled(true);
        ui.check_row(format!("Enable {label}"), &mut is_on);
    }
    ui.same_line();
    let node = ui.tree_node_config(label).default_open(false).push();
    crate::accessibility::record_tree_item(ui, label, true);
    if let Some(_open) = node {
        ui.muted_text(if is_on { "Active" } else { "Disabled" });
    }
}

fn value_row(ui: &Ui, label: &str, value: &str) {
    ui.plain_text(label);
    ui.same_line_with_pos(120.);
    ui.plain_text(value);
    record_last_value(ui, Role::StaticText, label, value, true);
}

/// The preview has one shape for now, thus its options are not available.
fn draw_preview_header(ui: &Ui, look: &GuiMaterialAppearance) {
    draw_preview_swatch(ui, &look.color);
    ui.same_line();
    disabled_button(ui, "Preview Options", false);
}

fn draw_preview_swatch(ui: &Ui, color: &str) {
    let origin = ui.cursor_screen_pos();
    let end = [origin[0] + 72., origin[1] + 72.];
    let list = ui.get_window_draw_list();
    list.add_rect(origin, end, [0.48, 0.50, 0.54, 1.0])
        .filled(true)
        .build();
    list.add_rect(origin, end, [0.75, 0.78, 0.82, 1.0]).build();
    ui.dummy([72., 72.]);
    record_last_value(ui, Role::StaticText, "Appearance Preview", color, true);
}

pub(super) fn draw_physical(ui: &Ui, draft: &mut GuiMaterial, footer: f32) {
    behavior_dropdown(ui, &mut draft.physical.behavior);
    ui.separator();
    let height = (ui.content_region_avail()[1] - footer).max(120.);
    let region = scroll_region(ui, "##mat-physical-scroll", [0., height]);
    if region.visible {
        draw_basic_thermal(ui, &mut draft.physical);
        draw_mechanical(ui, &mut draft.physical);
        draw_strength(ui, &mut draft.physical);
    }
}

fn behavior_dropdown(ui: &Ui, behavior: &mut GuiMaterialBehavior) {
    ui.plain_text("Behavior");
    ui.same_line_with_pos(120.);
    ui.set_next_item_width(-1.);
    let Some(_list) = ui.drop_list("Behavior", behavior.label()).open() else {
        return;
    };
    for option in GuiMaterialBehavior::ALL {
        if ui
            .choice_row_config(option.label())
            .selected(*behavior == option)
            .build()
        {
            *behavior = option;
        }
    }
}

fn draw_basic_thermal(ui: &Ui, phys: &mut GuiMaterialPhysics) {
    let node = ui
        .tree_node_config("Basic Thermal")
        .default_open(true)
        .push();
    crate::accessibility::record_tree_item(ui, "Basic Thermal", true);
    let Some(_open) = node else {
        return;
    };
    if phys.behavior == GuiMaterialBehavior::Orthotropic {
        draw_orthotropic_thermal(ui, phys);
    } else {
        draw_isotropic_thermal(ui, phys);
    }
}

fn draw_orthotropic_thermal(ui: &Ui, phys: &mut GuiMaterialPhysics) {
    let cond = &mut phys.thermal_conductivity;
    stepper_row(ui, "Thermal Conductivity X", "W/(m*K)", &mut cond[0], 0.5);
    stepper_row(ui, "Thermal Conductivity Y", "W/(m*K)", &mut cond[1], 0.5);
    stepper_row(ui, "Thermal Conductivity Z", "W/(m*K)", &mut cond[2], 0.5);
    stepper_row(
        ui,
        "Specific Heat",
        "J/(g*C)",
        &mut phys.specific_heat,
        0.05,
    );
    let exp = &mut phys.thermal_expansion;
    stepper_row(ui, "Thermal Expansion X", EXPANSION_UNIT, &mut exp[0], 0.5);
    stepper_row(ui, "Thermal Expansion Y", EXPANSION_UNIT, &mut exp[1], 0.5);
    stepper_row(ui, "Thermal Expansion Z", EXPANSION_UNIT, &mut exp[2], 0.5);
}

fn draw_isotropic_thermal(ui: &Ui, phys: &mut GuiMaterialPhysics) {
    let cond = &mut phys.thermal_conductivity[0];
    let exp = &mut phys.thermal_expansion[0];
    stepper_row(ui, "Thermal Conductivity", "W/(m*K)", cond, 0.5);
    stepper_row(
        ui,
        "Specific Heat",
        "J/(g*C)",
        &mut phys.specific_heat,
        0.05,
    );
    stepper_row(ui, "Thermal Expansion", EXPANSION_UNIT, exp, 0.5);
}

fn draw_mechanical(ui: &Ui, phys: &mut GuiMaterialPhysics) {
    let node = ui.tree_node_config("Mechanical").default_open(false).push();
    crate::accessibility::record_tree_item(ui, "Mechanical", true);
    let Some(_open) = node else {
        return;
    };
    if phys.behavior == GuiMaterialBehavior::Orthotropic {
        draw_orthotropic_mechanical(ui, phys);
    } else {
        draw_isotropic_mechanical(ui, phys);
    }
    stepper_row(ui, "Density", "g/cm^3", &mut phys.density, 0.1);
    stepper_row(
        ui,
        "Damping Coefficient",
        "",
        &mut phys.damping_coefficient,
        0.01,
    );
}

fn draw_orthotropic_mechanical(ui: &Ui, phys: &mut GuiMaterialPhysics) {
    let ym = &mut phys.youngs_modulus;
    stepper_row(ui, "Young's Modulus X", "GPa", &mut ym[0], 1.0);
    stepper_row(ui, "Young's Modulus Y", "GPa", &mut ym[1], 1.0);
    stepper_row(ui, "Young's Modulus Z", "GPa", &mut ym[2], 1.0);
    let pr = &mut phys.poissons_ratio;
    stepper_row(ui, "Poisson's Ratio XY", "", &mut pr[0], 0.01);
    stepper_row(ui, "Poisson's Ratio YZ", "", &mut pr[1], 0.01);
    stepper_row(ui, "Poisson's Ratio XZ", "", &mut pr[2], 0.01);
    let sm = &mut phys.shear_modulus;
    stepper_row(ui, "Shear Modulus XY", "GPa", &mut sm[0], 1.0);
    stepper_row(ui, "Shear Modulus YZ", "GPa", &mut sm[1], 1.0);
    stepper_row(ui, "Shear Modulus XZ", "GPa", &mut sm[2], 1.0);
}

fn draw_isotropic_mechanical(ui: &Ui, phys: &mut GuiMaterialPhysics) {
    stepper_row(
        ui,
        "Young's Modulus",
        "GPa",
        &mut phys.youngs_modulus[0],
        1.0,
    );
    stepper_row(ui, "Poisson's Ratio", "", &mut phys.poissons_ratio[0], 0.01);
    stepper_row(ui, "Shear Modulus", "GPa", &mut phys.shear_modulus[0], 1.0);
}

fn draw_strength(ui: &Ui, phys: &mut GuiMaterialPhysics) {
    let node = ui.tree_node_config("Strength").default_open(false).push();
    crate::accessibility::record_tree_item(ui, "Strength", true);
    let Some(_open) = node else {
        return;
    };
    stepper_row(ui, "Yield Strength", "MPa", &mut phys.yield_strength, 5.0);
    stepper_row(
        ui,
        "Tensile Strength",
        "MPa",
        &mut phys.tensile_strength,
        5.0,
    );
    ui.check_row("Thermally Treated", &mut phys.thermally_treated);
}

fn stepper_row(ui: &Ui, label: &str, unit: &str, value: &mut f64, step: f64) {
    let _id = ui.push_id(label);
    ui.plain_text(label);
    ui.same_line_with_pos(175.);
    stepper_input(ui, label, unit, value);
    stepper_buttons(ui, value, step);
}

fn stepper_input(ui: &Ui, label: &str, unit: &str, value: &mut f64) {
    let formatted = match unit {
        "" => format!("{value:.2}"),
        u => format!("{value:.2} {u}"),
    };
    let mut text = formatted.clone();
    ui.set_next_item_width(120.);
    if ui.input_text("##val", &mut text).build()
        && let Some(v) = text.split_whitespace().next().and_then(|s| s.parse().ok())
    {
        *value = v;
    }
    ui.tell_field(label, &formatted);
}

fn stepper_buttons(ui: &Ui, value: &mut f64, step: f64) {
    ui.same_line();
    if button(ui, "-", [22., 0.]) {
        *value = (*value - step).max(0.0);
    }
    ui.same_line();
    if button(ui, "+", [22., 0.]) {
        *value += step;
    }
}
