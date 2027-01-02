// SPDX-License-Identifier: GPL-2.0-only
//! Create Block without a window: its picks, its panel, and the block that it makes (#4430).

use super::{
    SketchToolKind, SketchToolSlice, block_stage::has_switch, tool_session::SketchInteractiveTool,
};
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions},
};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const LINE: SketchEntityId = SketchEntityId(3);
const CIRCLE: SketchEntityId = SketchEntityId(5);

/// A sketch with a line from (1, 1) to (3, 1), and a circle.
fn document() -> DocumentSketches {
    let mut geometry = Sketch2D::default();
    for (id, at) in [(1, [1., 1.]), (2, [3., 1.]), (4, [6., 6.])] {
        geometry.add_point(SketchEntityId(id), at).unwrap();
    }
    geometry.add_line(LINE, [1, 2].map(SketchEntityId)).unwrap();
    geometry.add_circle(CIRCLE, SketchEntityId(4), 1.).unwrap();
    let mut sketches = DocumentSketches::default();
    let plane = SketchPlane::new(
        [0.; 3],
        [1., 0., 0.],
        [0., 1., 0.],
        SketchPlaneOptions::default(),
    );
    sketches
        .add(SKETCH, "Sketch1", plane.unwrap(), geometry)
        .unwrap();
    sketches
}

fn tool() -> SketchInteractiveTool {
    SketchInteractiveTool::new(SketchToolKind::CreateBlock, ToolLaunchMode::Create)
}

fn pick(tool: &mut SketchInteractiveTool, id: &str, role: &str) {
    let (id, role) = (id.into(), role.into());
    let step = tool.on_viewport_pick(ToolPick::Entity { id, role });
    assert!(
        !matches!(step, ToolStepOutcome::Rejected { .. }),
        "{step:?}"
    );
}

fn is_on(tool: &SketchInteractiveTool, wanted: &str) -> bool {
    let sections = tool.panel_spec().sections.into_iter();
    let mut controls = sections.flat_map(|section| section.controls);
    controls.any(
        |it| matches!(it, PanelControlSpec::Toggle { label, checked: true, .. } if label == wanted),
    )
}

fn group(sketches: &mut DocumentSketches, tool: &SketchInteractiveTool) -> Result<u64, String> {
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let sheet = ParameterSheet::new(Default::default());
    SketchToolSlice::new(SketchToolKind::CreateBlock)
        .group_block(&tool.commit_values(), (sketches, SKETCH), &sheet, &mut ids)
        .map_err(|cause| cause.to_string())
}

#[test]
fn a_second_click_on_the_geometry_leaves_it_out() {
    let mut tool = tool();
    assert!(!tool.panel_spec().actions.can_ok);
    pick(&mut tool, "3@2 cm,1 cm", "line");
    assert!(tool.panel_spec().actions.can_apply);
    pick(&mut tool, "3@2.5 cm,1 cm", "line");
    assert!(!tool.panel_spec().actions.can_ok);
}

#[test]
fn the_insertion_point_is_one_click_and_the_next_one_replaces_it() {
    let mut tool = tool();
    pick(&mut tool, "3@2 cm,1 cm", "line");
    for end in ["1", "2"] {
        let _ = tool.on_panel_edit("insert_point", PanelValue::Toggle(true));
        assert!(is_on(&tool, "Insert Point") && !is_on(&tool, "Select"));
        pick(&mut tool, end, "point");
        assert!(is_on(&tool, "Select") && !is_on(&tool, "Insert Point"));
    }
    assert_eq!(tool.recipe.points, ["#2"]);
    assert_eq!(tool.recipe.entities.len(), 1);
}

#[test]
fn the_block_has_the_geometry_and_its_instance_is_where_the_geometry_was() {
    let (mut sketches, mut tool) = (document(), tool());
    pick(&mut tool, "3@2 cm,1 cm", "line");
    let _ = tool.on_panel_edit("insert_point", PanelValue::Toggle(true));
    pick(&mut tool, "2", "point");
    for (field, value) in [("text", "Bar"), ("description", "A bar")] {
        let _ = tool.on_panel_edit(field, PanelValue::Text(value.into()));
    }
    let _ = tool.on_panel_edit("insertion_visibility", PanelValue::Toggle(true));
    let instance = group(&mut sketches, &tool).unwrap();

    let definition = &sketches.block_definitions()[0];
    assert_eq!(
        (definition.name(), definition.description()),
        ("Bar", "A bar")
    );
    assert!(definition.insertion_point_visible());
    let ends: Vec<_> = definition
        .geometry()
        .points()
        .iter()
        .map(|it| it.position)
        .collect();
    assert_eq!(ends, [[-2., 0.], [0., 0.]]);
    let placed = sketches.get(SKETCH).unwrap();
    assert!(placed.geometry().lines().is_empty());
    assert_eq!(placed.geometry().circles().len(), 1);
    let [block] = placed.block_instances() else {
        panic!("one instance: {:?}", placed.block_instances());
    };
    assert_eq!((block.id().0, block.position()), (instance, [3., 1.]));
}

#[test]
fn a_used_name_is_refused_and_an_empty_name_is_not() {
    let (mut sketches, mut tool) = (document(), tool());
    pick(&mut tool, "3@2 cm,1 cm", "line");
    group(&mut sketches, &tool).unwrap();
    assert_eq!(sketches.block_definitions()[0].name(), "");
    let before = sketches.clone();
    let mut second = self::tool();
    pick(&mut second, "5@7 cm,6 cm", "circle");
    let refused = group(&mut sketches, &second).unwrap_err();
    assert!(refused.contains("expected a unique name"), "{refused}");
    assert_eq!(sketches, before);
}

#[test]
fn the_proposed_number_counts_all_definitions() {
    let mut sketches = document();
    for name in ["Block1", "a"] {
        sketches.define_empty_block(name).unwrap();
    }
    assert_eq!(SketchToolSlice::proposed_block_name(&sketches), "Block3");
    sketches.define_empty_block("Block4").unwrap();
    assert_eq!(SketchToolSlice::proposed_block_name(&sketches), "Block5");
}

#[test]
fn an_edited_block_takes_the_new_geometry_into_its_definition() {
    let (mut sketches, mut tool) = (document(), tool());
    pick(&mut tool, "3@2 cm,1 cm", "line");
    let _ = tool.on_panel_edit("insert_point", PanelValue::Toggle(true));
    pick(&mut tool, "1", "point");
    let block = SketchEntityId(group(&mut sketches, &tool).unwrap());
    let mut ids = RecipeIdAllocator::restore(Some(200), &[]).unwrap();
    let mark = sketches.open_block(SKETCH, block, &mut ids).unwrap();
    let mut geometry = sketches.get(SKETCH).unwrap().geometry().clone();
    assert_eq!(geometry.lines().len(), 1);
    let [center, circle] = [(); 2].map(|()| SketchEntityId(ids.allocate().unwrap()));
    geometry.add_point(center, [2., 2.]).unwrap();
    geometry.add_circle(circle, center, 0.5).unwrap();
    sketches.replace_geometry(SKETCH, geometry).unwrap();

    sketches.replace_edited_block(SKETCH, block, mark).unwrap();
    let definition = sketches.block_definitions()[0].geometry();
    assert_eq!(
        (definition.lines().len(), definition.circles().len()),
        (1, 1)
    );
    for at in [[0., 0.], [2., 0.], [1., 1.]] {
        assert!(
            definition.points().iter().any(|it| it.position == at),
            "{at:?}"
        );
    }
    let placed = sketches.get(SKETCH).unwrap();
    assert!(placed.geometry().lines().is_empty());
    assert_eq!(placed.geometry().circles().len(), 1);
    let refused = sketches.replace_edited_block(SKETCH, block, mark);
    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("expected geometry")
    );
}

#[test]
fn only_create_block_has_these_switches() {
    assert!(has_switch(SketchToolKind::CreateBlock, "insert_point"));
    assert!(!has_switch(SketchToolKind::PlaceBlock, "insert_point"));
}
