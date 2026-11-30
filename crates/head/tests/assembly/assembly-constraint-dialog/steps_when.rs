// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for `assembly/assembly-constraint-dialog`.
use super::super::*;
use super::setup::*;
use cucumber::when;
use oblikovati_gui::GuiAssemblyConstraintAction;
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab};

#[when("the user chooses Constrain on the Assemble ribbon")]
#[when("the user chooses Constrain again in the same application session")]
#[when("the user chooses Constrain again")]
#[when("the user opens Place Constraint on the first Assembly type")]
fn when_open_place_default(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 0, 0);
}

#[when(
    "the user opens Place Constraint on the fourth Assembly type with the first solution selected"
)]
fn when_open_place_insert(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 3, 0);
}

#[when("the user starts Place Constraint and selects the Tangent type and its second solution")]
#[when("the user starts Place Constraint and selects Tangent and its second solution")]
fn when_start_place_tangent_sol2(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 2, 1);
}

#[when("the user starts Place Constraint and selects Symmetry and its first solution")]
fn when_start_place_symmetry_sol1(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 4, 0);
}

#[when("the user starts Place Constraint and selects Transitional")]
fn when_start_place_transitional(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Transitional, 0, 0);
}

#[when("the user opens Place Constraint, chooses Angle, and selects the second solution")]
fn when_open_place_angle_sol2(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 1, 1);
}

#[when("the user chooses the Motion tab")]
fn when_tab_motion(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SelectTab(AssemblyConstraintTab::Motion),
    );
}

#[when("the user chooses the Transitional tab")]
fn when_tab_transitional(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SelectTab(AssemblyConstraintTab::Transitional),
    );
}

#[when("the user chooses the Constraint Set tab")]
fn when_tab_constraint_set(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SelectTab(AssemblyConstraintTab::ConstraintSet),
    );
}

#[when("the user selects the second type button")]
#[when("the user chooses the second type button")]
#[when("the user selects the second Assembly type")]
fn when_type_second(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectType(1));
}

#[when("the user selects the third type button")]
fn when_type_third(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectType(2));
}

#[when("the user selects the fourth type button")]
#[when("the user selects the fourth Assembly type")]
fn when_type_fourth(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectType(3));
}

#[when("the user selects the fifth type button")]
#[when("the user selects the fifth Assembly type")]
fn when_type_fifth(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectType(4));
}

#[when("the user selects the second solution button")]
#[when("the user selects the second solution")]
#[when("selects the second solution")]
#[when("the user switches from the first solution to the second solution")]
fn when_solution_second(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(1));
}

#[when("selects the first solution")]
fn when_solution_first(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(0));
}

#[when("the user selects the first solution and chooses OK")]
fn when_solution_first_ok(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(0));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user selects the third solution again")]
fn when_solution_third(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(2));
}

#[when("the user expands the dialog")]
fn when_expand_dialog(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
}

#[when("the user collapses the dialog")]
fn when_collapse_dialog(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(false));
}

#[when("the user checks Maximum")]
#[when("the user enables Maximum")]
fn when_enable_max(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
}

#[when("the user enables Minimum")]
fn when_enable_min(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
}

#[when("the user enables Maximum and Minimum")]
fn when_enable_both_limits(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
}

#[when("the user checks Use Offset As Resting Position")]
#[when("checks Use Offset As Resting Position")]
fn when_check_resting(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(true));
}

#[when("the user opens the menu beside selection control 2")]
#[when("the user opens the menu beside selection control 2 again")]
#[when("the user opens the Offset field menu")]
#[when("the user opens the relationship context menu")]
#[when("the user opens the Insert relationship context menu")]
#[when("the user reopens the Insert context menu")]
#[when("the user opens the Tangent context menu")]
#[when("the user reopens the Symmetry context menu")]
#[when("the user opens the constraint browser entry's context menu")]
fn when_open_menu_noop(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[when("the user chooses Multiselect")]
#[when("chooses Multiselect from the second selector menu")]
fn when_choose_multiselect(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetMultiselect(true));
}

#[when("the user chooses Single Selection")]
fn when_choose_single_select(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetMultiselect(false));
}

#[when("the user chooses the zero-millimeter entry")]
fn when_choose_zero_mm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("0.000 mm".into()),
    );
}

#[when("the user selects the assembly YZ origin plane in the browser")]
fn when_pick_asm_yz(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyOriginPlane(
            "YZ Plane".into(),
        )),
    );
}

#[when("the user selects the assembly XZ origin plane in the browser")]
fn when_pick_asm_xz(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyOriginPlane(
            "XZ Plane".into(),
        )),
    );
}

#[when("the user selects the assembly XY origin plane in the browser")]
#[when("the user clicks the assembly XY origin plane in the browser")]
fn when_pick_asm_xy(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyOriginPlane(
            "XY Plane".into(),
        )),
    );
}

#[when("the user selects the assembly X origin axis in the browser")]
#[when("the user clicks the assembly X origin axis in the browser")]
fn when_pick_asm_x_axis(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyOriginAxis(
            "X Axis".into(),
        )),
    );
}

#[when("clicks the assembly origin Center Point in the browser")]
fn when_pick_asm_center(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(
            AssemblyConstraintRef::AssemblyOriginCenterPoint,
        ),
    );
}

#[when("the user selects the component occurrence YZ origin plane in the browser")]
fn when_pick_occ_yz(world: &mut ApplicationWorld) {
    let occ = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: occ,
            plane: "YZ Plane".into(),
        }),
    );
}

#[when("the user selects the component occurrence XZ origin plane in the browser")]
fn when_pick_occ_xz(world: &mut ApplicationWorld) {
    let occ = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: occ,
            plane: "XZ Plane".into(),
        }),
    );
}

#[when("the user selects the component XY origin plane in the browser")]
#[when("the user selects the occurrence XY origin plane in the browser")]
fn when_pick_occ_xy(world: &mut ApplicationWorld) {
    let occ = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: occ,
            plane: "XY Plane".into(),
        }),
    );
}

#[when(
    "the user selects the assembly XY origin plane and the component XY origin plane in the browser"
)]
fn when_pick_both_xy(world: &mut ApplicationWorld) {
    when_pick_asm_xy(world);
    when_pick_occ_xy(world);
}

#[when("the user selects the occurrence X origin axis in the browser")]
fn when_pick_occ_x_axis(world: &mut ApplicationWorld) {
    let occ = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::OccurrenceOriginAxis {
            occurrence: occ,
            axis: "X Axis".into(),
        }),
    );
}

#[when("selects a planar face on the first solid in the viewport")]
#[when("the user selects a first planar face")]
#[when("selects the first solid face")]
#[when("the user clicks the observed planar side face of the solid")]
fn when_pick_first_planar_face(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&first, "Face:1", 40.0, 1.0)),
    );
}

#[when("the user selects a planar face on another solid")]
#[when("selects a planar face on another solid")]
#[when("the user clicks the observed planar face on another solid")]
#[when("the user selects the second solid face")]
#[when("the user picks the captured planar face on the second occurrence")]
fn when_pick_second_planar_face(world: &mut ApplicationWorld) {
    let second = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:2", 60.0, -1.0)),
    );
}

#[when("the user selects another solid face")]
fn when_pick_another_solid_face(world: &mut ApplicationWorld) {
    let second = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:3", 70.0, -1.0)),
    );
}

#[when("selects a planar face on each occurrence")]
fn when_pick_face_on_each_occurrence(world: &mut ApplicationWorld) {
    when_pick_first_planar_face(world);
    when_pick_second_planar_face(world);
}

#[when("selects the curved face as the first reference")]
#[when("selects the curved face around the first occurrence's opening")]
fn when_pick_first_curved_face(world: &mut ApplicationWorld) {
    let occ = if occurrence_names(world).iter().any(|n| n == "Component:2") {
        "Component:2".to_owned()
    } else {
        first_occurrence(world)
    };
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(curved_face(&occ, "Curved:1")),
    );
}

#[when("the user selects the face on the other occurrence")]
fn when_pick_other_occurrence_face(world: &mut ApplicationWorld) {
    let occ = first_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&occ, "Face:1", 0.0, 1.0)),
    );
}

#[when("the user selects the curved reference around the second occurrence's opening")]
fn when_pick_second_curved_ref(world: &mut ApplicationWorld) {
    let first_occ = dialog_snap(world)
        .first_ref
        .as_ref()
        .and_then(|r| r.occurrence_name())
        .map(ToOwned::to_owned);
    let occ = occurrence_names(world)
        .into_iter()
        .find(|n| Some(n.as_str()) != first_occ.as_deref())
        .unwrap_or_else(|| first_occurrence(world));
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(curved_face(&occ, "Curved:2")),
    );
}

#[when("selects a circular opening edge on the first occurrence")]
fn when_pick_first_opening_edge(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge(&first, "Opening:1")),
    );
}

#[when("the user selects an opening edge on the second occurrence")]
fn when_pick_second_opening_edge(world: &mut ApplicationWorld) {
    let second = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge(&second, "Opening:2")),
    );
}

#[when("the user selects the work plane in the browser")]
fn when_pick_wp1(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyWorkPlane {
            name: "Work Plane1".into(),
            offset_mm: 45.0,
        }),
    );
}

#[when("the user selects the 55 mm work plane in the browser")]
fn when_pick_wp2(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyWorkPlane {
            name: "Work Plane2".into(),
            offset_mm: 55.0,
        }),
    );
}

#[when("activates the third geometry selector and selects the 55 mm work plane in the browser")]
fn when_activate_sel3_and_pick_wp2(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetActiveSelector(2));
    when_pick_wp2(world);
}

#[when(
    "the user selects the movable occurrence's local X-directed edge from (0, 0, 0) to (40, 0, 0) mm"
)]
fn when_pick_x_edge(world: &mut ApplicationWorld) {
    let second = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(straight_edge(
            &second,
            "EdgeX",
            [0.0, 0.0, 0.0],
            [40.0, 0.0, 0.0],
        )),
    );
}

#[when(
    "the user selects the different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm on the movable occurrence"
)]
#[when(
    "selects the different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm on the movable occurrence"
)]
fn when_pick_y_edge(world: &mut ApplicationWorld) {
    let second = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(straight_edge(
            &second,
            "EdgeY",
            [0.0, 0.0, 0.0],
            [0.0, 30.0, 0.0],
        )),
    );
}

#[when("the user activates the second geometry selector")]
fn when_activate_sel2(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetActiveSelector(1));
}

#[when(
    "the user activates the second geometry selector and picks the captured planar face on the second occurrence"
)]
fn when_activate_sel2_and_pick_face(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetActiveSelector(1));
    when_pick_second_planar_face(world);
}

#[when("activates the third geometry selector")]
fn when_activate_sel3(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetActiveSelector(2));
}
