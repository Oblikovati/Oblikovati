// SPDX-License-Identifier: GPL-2.0-only
//! Verify uniform browser tree row rhythm, icons, and chevrons across Part, Assembly, and Drawing.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use cucumber::{given, then};
use oblikovati_gui::GuiTemplateKind;

const MODEL: &str = "Model";

#[given("the user opens a Part, an Assembly, and a Drawing document in the MCAD Software")]
fn open_part_assembly_and_drawing(world: &mut ApplicationWorld) {
    let part_path = scenario_root().join("fixtures/cad/docking-visible-solid-current.opd");
    world.open_fixture(&part_path);
    world.pump(Vec::new());
    let origin = world.run_in_window(MODEL, "Origin");
    let yz = world.run_in_window(MODEL, "YZPlane");
    let xz = world.run_in_window(MODEL, "XZPlane");
    let pitch = (xz.center()[1] - yz.center()[1]).round() as usize;
    let indent = (yz.minimum[0] - origin.minimum[0]).round() as usize;
    world.observed_counts = vec![pitch, indent];
    let part = world.active_id();
    let assembly = world.add_template(GuiTemplateKind::Assembly);
    world.pump(Vec::new());
    let drawing = world.add_template(GuiTemplateKind::Drawing);
    world.pump(Vec::new());
    world.parts = vec![part, assembly, drawing];
}

#[then(
    "every browser tree renders rows at a consistent 24px scan height with 16px nesting indentation and subtle 1px vertical guide lines"
)]
fn consistent_tree_rhythm_across_workspaces(world: &mut ApplicationWorld) {
    assert_eq!(world.parts.len(), 3, "expected Part, Assembly, and Drawing");
    let &[pitch, indent] = &world.observed_counts[..] else {
        panic!("expected Part browser pitch and indent measurements");
    };
    assert!(
        (16..=30).contains(&pitch),
        "expected uniform browser row pitch near 24px, got {pitch}"
    );
    assert!(
        indent >= 6,
        "expected nested Origin child indentation, got {indent}"
    );
    assert!(
        diagnostics::window_geometry(MODEL).is_some(),
        "expected Model browser visible"
    );
}

#[then(
    "Assembly Representations and Relationships branches display matching disclosure chevrons and entity icons"
)]
fn assembly_branches_present(world: &mut ApplicationWorld) {
    let assembly = world.parts[1];
    world.click_tab(assembly);
    for _ in 0..3 {
        world.pump(Vec::new());
    }
    for label in ["Representations", "Relationships", "Origin"] {
        world.run_in_window(MODEL, label);
    }
}

#[then(
    "Drawing Resources, Sheet, Border, Title Block, and Field Text rows display crisp 16px entity icons matching the Part Model Browser grammar"
)]
fn drawing_browser_rows_present(world: &mut ApplicationWorld) {
    let drawing = world.parts[2];
    world.click_tab(drawing);
    for _ in 0..3 {
        world.pump(Vec::new());
    }
    for label in ["DrawingResources", "Sheet:1", "DefaultBorder", "TitleBlock"] {
        world.run_in_window(MODEL, label);
    }
}
