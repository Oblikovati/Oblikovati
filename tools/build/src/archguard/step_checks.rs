// SPDX-License-Identifier: GPL-2.0-only
//! Counts of the Cucumber step bindings, and of the `#[then]` bindings that prove nothing (#4401).

use crate::process::BuildResult;
use std::{ops::AddAssign, path::Path};
use syn::{
    Attribute, Expr, File, ItemFn, Meta, Stmt,
    visit::{self, Visit},
};

use super::bdd_reachability::count_compiled_crate;

/// Highest number of `#[then]` bindings whose body has only general checks. Decrease this
/// number when you write a check; never increase it.
pub(crate) const MAX_GENERAL_THEN_BINDINGS: usize = 24;

/// Highest number of `#[then]` bindings that fail because they have no check. Decrease this
/// number when you write a check; never increase it.
pub(crate) const MAX_UNIMPLEMENTED_THEN_BINDINGS: usize = 7233;

/// Helpers whose result is the same for almost every state of the application, or that only do
/// an action or save a picture. The deleted ones stay here, so that they cannot come back.
const GENERAL_CHECKS: &[&str] = &[
    "assert_a11y_active",
    "assert_active_doc_open",
    "assert_appearances_listed",
    "assert_block_definitions_present",
    "assert_block_instances_present",
    "assert_bodies_readable",
    "assert_body_range_box_finite",
    "assert_camera_valid",
    "assert_commands_available",
    "assert_commands_listed",
    "assert_coordinate_frame_valid",
    "assert_dimensions_present",
    "assert_display_mode_valid",
    "assert_display_state_valid",
    "assert_dockable_windows_available",
    "assert_entities_present",
    "assert_format_modes_readable",
    "assert_materials_listed",
    "assert_model_healthy",
    "assert_model_tree_active",
    "assert_preferences_and_ui_registries",
    "assert_region_properties_valid",
    "assert_ribbon_populated",
    "assert_sketch_healthy",
    "assert_status_readable",
    "assert_status_ready",
    "assert_studio_visualization_ready",
    "assert_ui_contains_any",
    "assert_valid_solid_body",
    "assert_workspace_layout_valid",
    "assert_workspace_panels_ready",
    "capture_and_verify_vulkan_frame",
    "capture_assembly_frame",
    "capture_drawing_frame",
    "capture_viewport_frame",
    "click_control",
    "click_ui",
    "ensure_app_running",
    "ensure_live_part",
    "ensure_part_doc",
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
}

impl AddAssign for StepCounts {
    fn add_assign(&mut self, other: Self) {
        self.bindings += other.bindings;
        self.general += other.general;
        self.unimplemented += other.unimplemented;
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
        if called
            .iter()
            .flatten()
            .any(|name| name == "not_implemented")
        {
            self.unimplemented += checks;
        } else if every(GENERAL_CHECKS) {
            self.general += checks;
        }
        visit::visit_item_fn(self, item);
    }
}

/// The last name in the path of the function that the statement calls.
fn called_function(statement: &Stmt) -> Option<String> {
    let Stmt::Expr(Expr::Call(call), _) = statement else {
        return None;
    };
    let Expr::Path(function) = call.func.as_ref() else {
        return None;
    };
    let name = &function.path.segments.last()?.ident;
    Some(name.to_string())
}

fn is_step_attr(attr: &Attribute, keyword: &str) -> bool {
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
    if steps.bindings < min_bindings {
        violations.push(format!(
            "Ratchet: compiled Cucumber step-binding count dropped to {} in crates/bdd (minimum is {min_bindings})",
            steps.bindings
        ));
    }
    let limits = [
        (
            "only general checks",
            steps.general,
            MAX_GENERAL_THEN_BINDINGS,
        ),
        (
            "no check",
            steps.unimplemented,
            MAX_UNIMPLEMENTED_THEN_BINDINGS,
        ),
    ];
    for (what, count, limit) in limits {
        if count > limit {
            violations.push(format!(
                "Ratchet: {count} #[then] bindings in crates/bdd have {what} (maximum is {limit}); write a check of the step text with steps::expect (#4401)"
            ));
        }
    }
    Ok(())
}
