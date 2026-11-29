// SPDX-License-Identifier: GPL-2.0-only
//! Physical tab steps for `features/application/material-editor/material-editor.feature`.
use super::super::{ApplicationWorld, diagnostics};
use super::{EDITOR, click_in, click_point, given_open_generic_editor};
use cucumber::{given, then, when};

#[given("the editor is open for the captured isotropic material")]
fn assert_open_for_isotropic_material(_: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDITOR).is_some());
}

#[when("I choose Physical")]
fn choose_physical_tab(world: &mut ApplicationWorld) {
    click_in(world, EDITOR, "Physical");
}

#[given("the user selects the Generic document material, opens its editor and selects Physical")]
fn given_open_on_physical(world: &mut ApplicationWorld) {
    given_open_generic_editor(world);
    choose_physical_tab(world);
}

#[given("the Physical tab displays an isotropic material")]
#[then("Behavior displays Isotropic")]
fn behavior_displays_isotropic(world: &mut ApplicationWorld) {
    world.run_in_window(EDITOR, "Behavior");
    world.run_in_window(EDITOR, "Isotropic");
}

#[then(
    "Basic Thermal includes thermal conductivity, specific heat and thermal expansion coefficient"
)]
fn basic_thermal_isotropic(world: &mut ApplicationWorld) {
    let shown = world.window_text(EDITOR);
    for field in [
        "BasicThermal",
        "ThermalConductivity",
        "SpecificHeat",
        "ThermalExpansionCoefficient",
    ] {
        assert!(shown.contains(field), "{field}: {shown}");
    }
}

#[when("I expand Mechanical and Strength")]
fn expand_mechanical_and_strength(world: &mut ApplicationWorld) {
    click_in(world, EDITOR, "Mechanical");
    click_in(world, EDITOR, "Strength");
}

#[then(
    "Mechanical shows Young's modulus, Poisson's ratio, shear modulus, density and damping coefficient"
)]
fn mechanical_isotropic(world: &mut ApplicationWorld) {
    let shown = world.window_text(EDITOR);
    for field in [
        "Young'sModulus",
        "Poisson'sRatio",
        "ShearModulus",
        "Density",
        "DampingCoefficient",
    ] {
        assert!(shown.contains(field), "{field}: {shown}");
    }
}

#[then("Strength shows yield strength, tensile strength and a Thermally Treated checkbox")]
fn strength_fields(world: &mut ApplicationWorld) {
    scroll_physical(world, -4);
    let shown = world.window_text(EDITOR);
    for field in ["YieldStrength", "TensileStrength", "ThermallyTreated"] {
        assert!(shown.contains(field), "{field}: {shown}");
    }
}

#[then("applicable numeric fields show units and increment and decrement controls")]
fn numeric_fields_units_and_steppers(world: &mut ApplicationWorld) {
    scroll_physical(world, 6);
    let shown = world.window_text(EDITOR);
    for unit in ["W/(m*K)", "J/(kg*K)", "1/K", "GPa", "g/cm3"] {
        assert!(shown.contains(unit), "expected unit {unit} in {shown}");
    }
    let (position, size) = diagnostics::window_geometry(EDITOR).unwrap();
    let in_editor = |text: &str| {
        world
            .frame
            .runs
            .iter()
            .filter(|run| {
                let [x, y] = run.center();
                run.text == text
                    && x >= position[0]
                    && x <= position[0] + size[0]
                    && y >= position[1]
                    && y <= position[1] + size[1]
            })
            .count()
    };
    assert!(in_editor("-") >= 5, "expected decrement controls");
    assert!(in_editor("+") >= 5, "expected increment controls");
}

#[when("I open Behavior")]
fn open_behavior(world: &mut ApplicationWorld) {
    let label = world.run_in_window(EDITOR, "Behavior");
    click_point(world, [label.minimum[0] - 50., label.center()[1]]);
}

#[then("it offers Isotropic, Orthotropic and Transverse Isotropic")]
fn behavior_choices(world: &mut ApplicationWorld) {
    for choice in ["Isotropic", "Orthotropic", "Transverse Isotropic"] {
        world.expect_text(choice);
    }
}

#[when("I choose Orthotropic")]
fn choose_orthotropic(world: &mut ApplicationWorld) {
    let center = world.run("Orthotropic").center();
    click_point(world, center);
}

#[then("thermal expansion and conductivity have X, Y and Z fields")]
fn orthotropic_thermal_fields(world: &mut ApplicationWorld) {
    let shown = world.window_text(EDITOR);
    for field in [
        "ThermalConductivityX",
        "ThermalConductivityY",
        "ThermalConductivityZ",
        "ThermalExpansionX",
        "ThermalExpansionY",
        "ThermalExpansionZ",
    ] {
        assert!(shown.contains(field), "{field}: {shown}");
    }
}

#[then("directional mechanical fields are displayed")]
fn orthotropic_mechanical_fields(world: &mut ApplicationWorld) {
    let shown = world.window_text(EDITOR);
    for field in ["Young'sModulusX", "Young'sModulusY", "Young'sModulusZ"] {
        assert!(shown.contains(field), "{field}: {shown}");
    }
}

#[then("the property area can scroll when its content exceeds the available height")]
fn property_area_scrolls(world: &mut ApplicationWorld) {
    let before = world.run_in_window(EDITOR, "ThermalConductivityX").center()[1];
    scroll_physical(world, -6);
    let shown = world.window_text(EDITOR);
    assert!(
        shown.contains("ShearModulusXZ") || shown.contains("DampingCoefficient"),
        "expected scrolled orthotropic fields in {shown}"
    );
    scroll_physical(world, 6);
    let after = world.run_in_window(EDITOR, "ThermalConductivityX").center()[1];
    assert!(
        (before - after).abs() < 4.,
        "expected scroll back to top ({before} vs {after})"
    );
}

#[when("I choose Isotropic")]
fn choose_isotropic(world: &mut ApplicationWorld) {
    open_behavior(world);
    let center = world.run("Isotropic").center();
    click_point(world, center);
}

#[then("the scalar thermal and mechanical fields return")]
fn scalar_fields_return(world: &mut ApplicationWorld) {
    let shown = world.window_text(EDITOR);
    for field in [
        "ThermalConductivity",
        "ThermalExpansionCoefficient",
        "Young'sModulus",
        "Poisson'sRatio",
        "ShearModulus",
    ] {
        assert!(shown.contains(field), "{field}: {shown}");
    }
    assert!(!shown.contains("ThermalConductivityX"), "{shown}");
    assert!(!shown.contains("Young'sModulusX"), "{shown}");
}

fn scroll_physical(world: &mut ApplicationWorld, notches: i32) {
    use oblikovati_viewport::{ViewportEvent, ViewportInput};
    let (position, size) = diagnostics::window_geometry(EDITOR).unwrap();
    let at =
        diagnostics::pointer_pixels([position[0] + size[0] * 0.5, position[1] + size[1] * 0.5]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: at,
        modifiers: Default::default(),
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
        position: at,
        notches,
    })]);
    world.pump(Vec::new());
}
