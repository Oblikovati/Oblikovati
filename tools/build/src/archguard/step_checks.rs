// SPDX-License-Identifier: GPL-2.0-only
//! Counts of the Cucumber step bindings, and of the `#[then]` bindings that prove nothing (#4401).

use crate::process::BuildResult;
use std::{ops::AddAssign, path::Path};
use syn::{
    Attribute, Expr, ExprCall, File, ItemFn, Lit, Meta, Stmt,
    visit::{self, Visit},
};

use super::bdd_reachability::count_compiled_crate;

/// Highest number of `#[then]` bindings whose body has only general checks. Decrease this
/// number when you write a check; never increase it. It was 0 until the list got
/// `assert_sketch_entities`, `assert_viewport_display_mode`, and `interaction_idle` (#4453): the
/// steps that remain were there before, but nobody counted them.
pub(crate) const MAX_GENERAL_THEN_BINDINGS: usize = 225;

/// Highest number of `#[then]` bindings that fail because they have no check. Decrease this
/// number when you write a check; never increase it.
pub(crate) const MAX_UNIMPLEMENTED_THEN_BINDINGS: usize = 52;

/// Highest number of steps that look for a control with the name of an action, such as "drags".
/// No window has that control, thus the step fails always and tells a wrong cause (#4404).
/// Decrease this number when you write the action; never increase it.
pub(crate) const MAX_ACTION_NAMED_CONTROLS: usize = 0;

/// Names that a generator took from the sentence of a step, not from a window.
const ACTION_NAMES: &[&str] = &[
    "activate",
    "activates",
    "adds",
    "attempts",
    "clear",
    "clears",
    "click",
    "clicks",
    "dismiss",
    "dismisses",
    "docks",
    "double-click",
    "double-clicks",
    "drag",
    "drags",
    "hover",
    "hovers",
    "inserts",
    "reactivates",
    "releases",
    "reopen",
    "reopens",
    "restarts",
    "restores",
    "right-click",
    "right-clicks",
    "selects",
    "switch",
    "transfers",
];

/// Helpers whose result is the same for almost every state of the application, or that only do
/// an action or save a picture. The deleted ones stay here, so that they cannot come back.
pub(super) const GENERAL_CHECKS: &[&str] = &[
    "active_doc",
    "assert_a11y_active",
    "assert_active_doc_open",
    "assert_appearances_listed",
    "assert_block_definitions_present",
    "assert_block_instances_present",
    "assert_bodies_readable",
    "assert_body_range_box_finite",
    "assert_camera_pose_valid",
    "assert_camera_valid",
    "assert_commands_available",
    "assert_commands_listed",
    "assert_coordinate_frame_valid",
    "assert_dimensions_present",
    "assert_display_mode_valid",
    "assert_display_state_valid",
    "assert_dockable_windows_available",
    "assert_entities_present",
    "assert_features_healthy_min",
    "assert_format_modes_readable",
    "assert_interaction_or_status_active",
    "assert_mass_properties_finite",
    "assert_materials_listed",
    "assert_model_healthy",
    "assert_model_tree_active",
    "assert_open_documents_min",
    "assert_option_groups_min",
    "assert_preferences_and_ui_registries",
    "assert_region_properties_valid",
    "assert_ribbon_populated",
    "assert_sketch_entities",
    "assert_sketch_healthy",
    "assert_status_readable",
    "assert_status_ready",
    "assert_studio_visualization_ready",
    "assert_surface_health_and_bodies",
    "assert_ui_contains_any",
    "assert_valid_solid_body",
    "assert_viewport_display_mode",
    "assert_workspace_layout_valid",
    "assert_workspace_panels_ready",
    "camera_distance_valid",
    "capture_and_verify_vulkan_frame",
    "capture_assembly_frame",
    "capture_drawing_frame",
    "capture_viewport_frame",
    "click_control",
    "click_ui",
    "ensure_app_running",
    "ensure_live_part",
    "ensure_part_doc",
    "interaction_idle",
    "solid_visible",
    "verify_dimensions_queried",
    "verify_frame",
    "verify_live_viewport",
    "verify_sketch_status_ready",
    "verify_undo_state",
];

/// Step bindings of one source file, or of the full crate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StepCounts {
    pub(crate) bindings: usize,
    pub(crate) general: usize,
    pub(crate) unimplemented: usize,
    pub(crate) action_names: usize,
}

impl AddAssign for StepCounts {
    fn add_assign(&mut self, other: Self) {
        self.bindings += other.bindings;
        self.general += other.general;
        self.unimplemented += other.unimplemented;
        self.action_names += other.action_names;
    }
}

/// Count the step bindings of one parsed file.
///
/// # Example
/// ```ignore
/// let file = syn::parse_file("#[then(\"a\")] fn a(w: &W) { click_ui(w, \"OK\"); }").unwrap();
/// assert_eq!(count_steps(&file).general, 1);
/// ```
pub(crate) fn count_steps(file: &File) -> StepCounts {
    let mut counts = StepCounts::default();
    counts.visit_file(file);
    counts
}

impl<'ast> Visit<'ast> for StepCounts {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        let is_step = ["given", "when", "then"]
            .iter()
            .any(|k| is_step_attr(attr, k));
        self.bindings += usize::from(is_step);
        visit::visit_attribute(self, attr);
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        let name = function_name(call).unwrap_or_default();
        let finds_control = name.ends_with("_control") || name.contains("widget");
        let is_action = |argument: &Expr| {
            text_of(argument).is_some_and(|text| ACTION_NAMES.contains(&text.as_str()))
        };
        self.action_names += usize::from(finds_control && call.args.iter().any(is_action));
        visit::visit_expr_call(self, call);
    }

    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        let checks = item
            .attrs
            .iter()
            .filter(|a| is_step_attr(a, "then"))
            .count();
        let called: Vec<Option<String>> = item.block.stmts.iter().map(called_function).collect();
        let every = |known: &[&str]| {
            let is_known =
                |name: &Option<String>| name.as_deref().is_some_and(|name| known.contains(&name));
            called.iter().all(is_known)
        };
        if has_no_check(item) {
            self.unimplemented += checks;
        } else if every(GENERAL_CHECKS) {
            self.general += checks;
        }
        visit::visit_item_fn(self, item);
    }
}

/// True for a step that only tells that its check is not written.
pub(super) fn has_no_check(item: &ItemFn) -> bool {
    let mut called = item.block.stmts.iter().filter_map(called_function);
    called.any(|name| name == "not_implemented")
}

/// The last name in the path of the function that the statement calls.
fn called_function(statement: &Stmt) -> Option<String> {
    let expr = match statement {
        Stmt::Expr(expr, _) => expr,
        Stmt::Local(local) => local
            .init
            .as_ref()
            .filter(|init| init.diverge.is_none())?
            .expr
            .as_ref(),
        _ => return None,
    };
    let Expr::Call(call) = expr else {
        return None;
    };
    function_name(call)
}

fn text_of(argument: &Expr) -> Option<String> {
    let Expr::Lit(literal) = argument else {
        return None;
    };
    let Lit::Str(text) = &literal.lit else {
        return None;
    };
    Some(text.value())
}

fn function_name(call: &ExprCall) -> Option<String> {
    let Expr::Path(function) = call.func.as_ref() else {
        return None;
    };
    let name = &function.path.segments.last()?.ident;
    Some(name.to_string())
}

pub(super) fn is_step_attr(attr: &Attribute, keyword: &str) -> bool {
    let names: Vec<String> = attr
        .path()
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect();
    let own = matches!(names.as_slice(), [name] if name == keyword);
    let full = matches!(names.as_slice(), [krate, name] if krate == "cucumber" && name == keyword);
    matches!(attr.meta, Meta::List(_)) && (own || full)
}

/// Check the minimum of all bindings, and the two maximums of the bindings that prove nothing.
pub(crate) fn check_step_ratchets(
    root: &Path,
    min_bindings: usize,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let steps = count_compiled_crate(&root.join("crates/bdd"))?.steps;
    violations.extend(too_few_bindings(&steps, min_bindings));
    if steps.action_names > MAX_ACTION_NAMED_CONTROLS {
        violations.push(format!(
            "Ratchet: {} steps in crates/bdd look for a control with the name of an action (maximum is {MAX_ACTION_NAMED_CONTROLS}); do the action with real input (#4404)",
            steps.action_names
        ));
    }
    violations.extend(too_many_empty_checks(&steps));
    Ok(())
}

fn too_few_bindings(steps: &StepCounts, minimum: usize) -> Option<String> {
    let count = steps.bindings;
    (count < minimum).then(|| {
        format!("Ratchet: compiled Cucumber step-binding count dropped to {count} in crates/bdd (minimum is {minimum})")
    })
}

/// The `#[then]` bindings that cannot find a defect, when there are more than the stored maximum.
fn too_many_empty_checks(steps: &StepCounts) -> impl Iterator<Item = String> {
    let general = (
        "only general checks",
        steps.general,
        MAX_GENERAL_THEN_BINDINGS,
    );
    let missing = (
        "no check",
        steps.unimplemented,
        MAX_UNIMPLEMENTED_THEN_BINDINGS,
    );
    let limits = [general, missing].into_iter();
    limits.filter(|(_, count, limit)| count > limit).map(|(what, count, limit)| {
        format!(
            "Ratchet: {count} #[then] bindings in crates/bdd have {what} (maximum is {limit}); write a check of the step text with steps::expect (#4401)"
        )
    })
}
