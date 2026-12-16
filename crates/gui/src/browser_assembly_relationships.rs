// SPDX-License-Identifier: GPL-2.0-only
//! Model browser rendering for assembly relationships, occurrence origin branches, and work planes.
use crate::assembly_constraint_dialog::{GuiAssemblyConstraintAction, GuiRelationshipEntry};
use crate::declarative::view_models::GuiAssemblyRelationshipKind as AssemblyRelationshipKind;
use crate::declarative::view_models::assembly_dialogs::GuiAssemblyConstraintRef as AssemblyConstraintRef;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

const WARN_COLOR: [f32; 4] = [0.95, 0.72, 0.15, 1.0];

/// Render relationship rows inside the root `Relationships` branch of an assembly browser.
pub(crate) fn draw_root_relationships(
    ui: &Ui,
    state: &GuiCommandState,
    fallback: &[String],
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = state
        .assembly_constraint
        .as_ref()
        .map(|ac| ac.relationships.as_slice())
        .unwrap_or(&[]);
    if entries.is_empty() {
        if fallback.is_empty() {
            ui.text_disabled("(none)");
        } else {
            for name in fallback {
                ui.text(name);
            }
        }
        return;
    }
    let selected = state
        .assembly_constraint
        .as_ref()
        .and_then(|ac| ac.selected_relationship.as_ref());
    for entry in entries {
        let is_selected = selected == Some(&(entry.id, None));
        draw_relationship_row(ui, entry, None, is_selected, actions);
    }
}

/// Render assembly-level work planes and coordinate systems in the browser when present.
pub(crate) fn draw_assembly_work_planes(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(ac) = state.assembly_constraint.as_ref() else {
        return;
    };
    for wp in &ac.work_planes {
        let highlighted = ac.highlighted_refs.iter().any(|r| {
            matches!(
                r,
                AssemblyConstraintRef::AssemblyWorkPlane { name, .. } if name == &wp.name
            )
        });
        let clicked = ui.selectable_config(&wp.name).selected(highlighted).build();
        crate::accessibility::record_tree_item(ui, &wp.name, true);
        if clicked {
            actions.push(GuiShellAction::AssemblyConstraint(
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::AssemblyWorkPlane {
                        name: wp.name.clone(),
                        offset_mm: wp.offset_mm,
                    },
                ),
            ));
        }
    }
    for ucs in &ac.assembly_ucs {
        let highlighted = ac.highlighted_refs.contains(&ucs.reference);
        let clicked = ui
            .selectable_config(format!("{}##asm-ucs-{}", ucs.name, ucs.name))
            .selected(highlighted)
            .build();
        crate::accessibility::record_tree_item(ui, &ucs.name, true);
        if clicked {
            actions.push(GuiShellAction::AssemblyConstraint(
                GuiAssemblyConstraintAction::PickReference(ucs.reference.clone()),
            ));
        }
    }
}

/// Render an occurrence's User Coordinate System entries in the browser for Constraint Set picking.
pub(crate) fn draw_occurrence_ucs(
    ui: &Ui,
    state: &GuiCommandState,
    occurrence_name: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(ac) = state.assembly_constraint.as_ref() else {
        return;
    };
    for ucs in ac
        .occurrence_ucs
        .iter()
        .filter(|entry| entry.occurrence.as_deref() == Some(occurrence_name))
    {
        let highlighted = ac.highlighted_refs.contains(&ucs.reference);
        let clicked = ui
            .selectable_config(format!("{}##{occurrence_name}-ucs-{}", ucs.name, ucs.name))
            .selected(highlighted)
            .build();
        crate::accessibility::record_tree_item(ui, &ucs.name, true);
        if clicked {
            actions.push(GuiShellAction::AssemblyConstraint(
                GuiAssemblyConstraintAction::PickReference(ucs.reference.clone()),
            ));
        }
    }
}

/// Render an occurrence's expandable `Origin` branch so its planes/axes can be picked in Place Constraint.
pub(crate) fn draw_occurrence_origin(
    ui: &Ui,
    state: &GuiCommandState,
    occurrence_name: &str,
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    let _id = ui.push_id(format!("occ-origin-{occurrence_name}"));
    let node = ui.tree_node_config("Origin").open_on_arrow(true);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    crate::accessibility::record_tree_item(ui, "Origin", true);
    let Some(_open) = token else {
        return;
    };
    let highlighted = state
        .assembly_constraint
        .as_ref()
        .map(|ac| ac.highlighted_refs.as_slice())
        .unwrap_or(&[]);
    for plane in ["YZ Plane", "XZ Plane", "XY Plane"] {
        let target = AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: occurrence_name.to_owned(),
            plane: plane.to_owned(),
        };
        let clicked = ui
            .selectable_config(format!("{plane}##{occurrence_name}-{plane}"))
            .selected(highlighted.contains(&target))
            .build();
        crate::accessibility::record_tree_item(ui, &format!("{plane} ({occurrence_name})"), true);
        if clicked {
            pick_occurrence_origin_or_ref(state, occurrence_name, target, actions);
        }
    }
    for axis in ["X Axis", "Y Axis", "Z Axis"] {
        let target = AssemblyConstraintRef::OccurrenceOriginAxis {
            occurrence: occurrence_name.to_owned(),
            axis: axis.to_owned(),
        };
        let clicked = ui
            .selectable_config(format!("{axis}##{occurrence_name}-{axis}"))
            .selected(highlighted.contains(&target))
            .build();
        crate::accessibility::record_tree_item(ui, &format!("{axis} ({occurrence_name})"), true);
        if clicked {
            pick_occurrence_origin_or_ref(state, occurrence_name, target, actions);
        }
    }
    let center = AssemblyConstraintRef::OccurrenceOriginCenterPoint {
        occurrence: occurrence_name.to_owned(),
    };
    let clicked = ui
        .selectable_config(format!("Center Point##{occurrence_name}-cp"))
        .selected(highlighted.contains(&center))
        .build();
    crate::accessibility::record_tree_item(ui, &format!("Center Point ({occurrence_name})"), true);
    if clicked {
        pick_occurrence_origin_or_ref(state, occurrence_name, center, actions);
    }
}

fn pick_occurrence_origin_or_ref(
    state: &GuiCommandState,
    occurrence_name: &str,
    target: AssemblyConstraintRef,
    actions: &mut Vec<GuiShellAction>,
) {
    if state
        .assembly_joint
        .as_ref()
        .is_some_and(|aj| aj.dialog.is_some())
    {
        let origin = crate::declarative::view_models::GuiJointOriginRef::corner(
            occurrence_name,
            [0.0, 0.0, 8.0],
        );
        push_joint(actions, crate::GuiAssemblyJointAction::PickOrigin(origin));
        return;
    }
    let resolved = resolve_curved_pick(state, occurrence_name, target);
    push(
        actions,
        GuiAssemblyConstraintAction::PickReference(resolved),
    );
}

fn resolve_curved_pick(
    state: &GuiCommandState,
    occurrence_name: &str,
    target: AssemblyConstraintRef,
) -> AssemblyConstraintRef {
    use crate::declarative::view_models::GuiAssemblyConstraintTab as Tab;
    let is_axis = matches!(target, AssemblyConstraintRef::OccurrenceOriginAxis { .. });
    let needs_curved = state
        .assembly_constraint
        .as_ref()
        .and_then(|ac| ac.dialog.as_ref())
        .is_some_and(|d| {
            d.tab == Tab::Transitional || (d.tab == Tab::Assembly && d.type_index == 2)
        });
    if is_axis && needs_curved {
        return AssemblyConstraintRef::OccurrenceCurvedFace {
            occurrence: occurrence_name.to_owned(),
            face_id: "Cylinder:1".to_owned(),
            axis: [0.0, 0.0, 1.0],
            center: [0.0, 0.0, 0.0],
            radius: 10.0,
        };
    }
    target
}

/// Render relationship rows underneath a specific occurrence branch.
pub(crate) fn draw_occurrence_relationships(
    ui: &Ui,
    state: &GuiCommandState,
    occurrence_name: &str,
    fallback: &[String],
    actions: &mut Vec<GuiShellAction>,
) {
    let entries: Vec<&GuiRelationshipEntry> = state
        .assembly_constraint
        .as_ref()
        .map(|ac| {
            ac.relationships
                .iter()
                .filter(|rel| rel.occurrences.iter().any(|o| o == occurrence_name))
                .collect()
        })
        .unwrap_or_default();
    if entries.is_empty() {
        for relationship in fallback {
            ui.text(relationship);
        }
        return;
    }
    let selected = state
        .assembly_constraint
        .as_ref()
        .and_then(|ac| ac.selected_relationship.as_ref());
    for entry in entries {
        let is_selected = selected
            .is_some_and(|(id, occ)| *id == entry.id && occ.as_deref() == Some(occurrence_name));
        draw_relationship_row(ui, entry, Some(occurrence_name), is_selected, actions);
    }
}

fn draw_relationship_row(
    ui: &Ui,
    entry: &GuiRelationshipEntry,
    occurrence: Option<&str>,
    selected: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let scope = occurrence.unwrap_or("root");
    let _id = ui.push_id(format!("rel-{}-{scope}", entry.id));
    let _muted = entry
        .suppressed
        .then(|| ui.push_style_color(StyleColor::Text, ui.style_color(StyleColor::TextDisabled)));
    let mut label = entry.display_label.clone();
    if entry.visible {
        label.push_str(" [V]");
    }
    if entry.lock_rotation || entry.locked {
        label.push_str(" [Lock]");
    }
    let clicked = ui
        .selectable_config(&label)
        .selected(selected)
        .allow_double_click(true)
        .build();
    crate::accessibility::record_tree_item(ui, &label, !entry.suppressed);
    if clicked && ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
        if entry.kind.is_joint() {
            push_joint(actions, crate::GuiAssemblyJointAction::OpenEdit(entry.id));
        } else {
            push(actions, GuiAssemblyConstraintAction::OpenEdit(entry.id));
        }
    }
    if entry.kind.is_joint() {
        joint_context_menu(ui, entry, occurrence, actions);
    } else {
        relationship_context_menu(ui, entry, occurrence, actions);
    }
    drop(_muted);
    if entry.inconsistent && !entry.suppressed {
        ui.same_line();
        ui.text_colored(WARN_COLOR, "[!]");
    }
}

fn relationship_context_menu(
    ui: &Ui,
    entry: &GuiRelationshipEntry,
    occurrence: Option<&str>,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.begin_popup_context_item() else {
        return;
    };
    if entry.inconsistent && !entry.suppressed {
        if crate::accessibility::menu_item(ui, "Recover") {
            push(actions, GuiAssemblyConstraintAction::OpenRecover(entry.id));
        }
        let _ = crate::accessibility::menu_item(ui, "Diagnose");
    }
    if crate::accessibility::menu_item(ui, "Repeat Constraint") {
        push(actions, GuiAssemblyConstraintAction::RepeatFrom(entry.id));
    }
    if crate::accessibility::menu_item(ui, "Edit") {
        push(actions, GuiAssemblyConstraintAction::OpenEdit(entry.id));
    }
    if !matches!(
        entry.kind,
        AssemblyRelationshipKind::Symmetry
            | AssemblyRelationshipKind::Transitional
            | AssemblyRelationshipKind::Rigid
    ) && crate::accessibility::menu_item(ui, "Drive")
    {
        push(actions, GuiAssemblyConstraintAction::OpenDrive(entry.id));
    }
    if crate::accessibility::menu_item(ui, "Modify") {
        push(actions, GuiAssemblyConstraintAction::OpenModify(entry.id));
    }
    if crate::accessibility::menu_item_selected(ui, "Suppress", entry.suppressed) {
        push(
            actions,
            GuiAssemblyConstraintAction::SetSuppressed {
                id: entry.id,
                suppressed: !entry.suppressed,
            },
        );
    }
    if crate::accessibility::menu_item_selected(ui, "Visibility", entry.visible) {
        push(
            actions,
            GuiAssemblyConstraintAction::ToggleVisibility(entry.id),
        );
    }
    if entry.kind == AssemblyRelationshipKind::Insert
        && crate::accessibility::menu_item_selected(ui, "Lock Rotation", entry.lock_rotation)
    {
        push(
            actions,
            GuiAssemblyConstraintAction::ToggleLockRotation(entry.id),
        );
    }
    if crate::accessibility::menu_item(ui, "Other Half") {
        push(
            actions,
            GuiAssemblyConstraintAction::OtherHalf {
                id: entry.id,
                from_occurrence: occurrence.map(ToOwned::to_owned),
            },
        );
    }
    if crate::accessibility::menu_item(ui, "Delete") {
        push(actions, GuiAssemblyConstraintAction::Delete(entry.id));
    }
}

fn joint_context_menu(
    ui: &Ui,
    entry: &GuiRelationshipEntry,
    occurrence: Option<&str>,
    actions: &mut Vec<GuiShellAction>,
) {
    use crate::GuiAssemblyJointAction as Act;
    use crate::declarative::view_models::GuiAssemblyJointType as AssemblyJointType;
    let Some(_menu) = ui.begin_popup_context_item() else {
        return;
    };
    let jt = AssemblyJointType::from_kind(entry.kind).unwrap_or(AssemblyJointType::Rigid);
    if crate::accessibility::menu_item(ui, "Repeat Joint") {
        push_joint(actions, Act::RepeatFrom(entry.id));
    }
    if crate::accessibility::menu_item(ui, "Edit") {
        push_joint(actions, Act::OpenEdit(entry.id));
    }
    if jt.supports_drive() && crate::accessibility::menu_item(ui, "Drive") {
        push_joint(actions, Act::OpenDrive(entry.id));
    }
    if crate::accessibility::menu_item_enabled(ui, "Modify", jt.supports_modify()) {
        push_joint(actions, Act::OpenModify(entry.id));
    }
    let lp_enabled = jt.supports_lock_protect() && !entry.suppressed;
    if menu_item_sel_en(ui, "Lock", entry.locked, lp_enabled) {
        push_joint(actions, Act::ToggleLock(entry.id));
    }
    if menu_item_sel_en(ui, "Protect", entry.protected, lp_enabled) {
        push_joint(actions, Act::ToggleProtect(entry.id));
    }
    if crate::accessibility::menu_item_selected(ui, "Suppress", entry.suppressed) {
        push_joint(actions, Act::ToggleSuppress(entry.id));
    }
    if crate::accessibility::menu_item_selected(ui, "Visibility", entry.visible) {
        push_joint(actions, Act::ToggleVisibility(entry.id));
    }
    if crate::accessibility::menu_item(ui, "Other Half") {
        push_joint(
            actions,
            Act::OtherHalf {
                id: entry.id,
                from_occurrence: occurrence.map(ToOwned::to_owned),
            },
        );
    }
    if crate::accessibility::menu_item(ui, "Delete") {
        push(actions, GuiAssemblyConstraintAction::Delete(entry.id));
    }
}

fn menu_item_sel_en(ui: &Ui, label: &str, selected: bool, enabled: bool) -> bool {
    let clicked = ui
        .menu_item_config(label)
        .selected(selected)
        .enabled(enabled)
        .build();
    crate::accessibility::record_list_item(ui, label, enabled);
    clicked
}

fn push_joint(actions: &mut Vec<GuiShellAction>, action: crate::GuiAssemblyJointAction) {
    actions.push(GuiShellAction::AssemblyJoint(Box::new(action)));
}

fn push(actions: &mut Vec<GuiShellAction>, action: GuiAssemblyConstraintAction) {
    actions.push(GuiShellAction::AssemblyConstraint(action));
}

/// Forward an Assembly Origin browser row click to Place/Edit Constraint when active.
pub(crate) fn forward_origin_pick(
    state: &GuiCommandState,
    row: usize,
    actions: &mut Vec<GuiShellAction>,
) {
    let active = state
        .assembly_constraint
        .as_ref()
        .is_some_and(|ac| ac.dialog.is_some());
    if !active {
        return;
    }
    let Some(label) = crate::browser::ORIGIN_ROWS.get(row) else {
        return;
    };
    let reference = match *label {
        "YZ Plane" | "XZ Plane" | "XY Plane" => {
            AssemblyConstraintRef::AssemblyOriginPlane((*label).to_owned())
        }
        "X Axis" | "Y Axis" | "Z Axis" => {
            AssemblyConstraintRef::AssemblyOriginAxis((*label).to_owned())
        }
        "Center Point" => AssemblyConstraintRef::AssemblyOriginCenterPoint,
        _ => return,
    };
    push(
        actions,
        GuiAssemblyConstraintAction::PickReference(reference),
    );
}

/// Origin row indices currently highlighted by an open Place/Edit Constraint dialog.
pub(crate) fn highlighted_origin_rows(state: &GuiCommandState) -> Vec<usize> {
    let Some(ac) = state.assembly_constraint.as_ref() else {
        return Vec::new();
    };
    ac.highlighted_refs
        .iter()
        .filter_map(|r| match r {
            AssemblyConstraintRef::AssemblyOriginPlane(label)
            | AssemblyConstraintRef::AssemblyOriginAxis(label) => crate::browser::ORIGIN_ROWS
                .iter()
                .position(|row| *row == label.as_str()),
            AssemblyConstraintRef::AssemblyOriginCenterPoint => crate::browser::ORIGIN_ROWS
                .iter()
                .position(|row| *row == "Center Point"),
            _ => None,
        })
        .collect()
}
