// SPDX-License-Identifier: GPL-2.0-only
//! Unified vertical-slice registration into `CommandCatalog`, `CommandRepl`, and `KeyboardRouter`.

use crate::{standalone_panel_tool::StitchSurfaceSlice, update_slice::CheckForUpdatesSlice};
use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_assets::AssetCommandSlice;
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, CommandSlice, InteractiveTool, KeyboardRouter, ToolLaunchMode,
};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_parameters::{ManageParametersSlice, ParameterSheet};
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
use oblikovati_sketch::{
    SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice,
};

/// Build a [`CommandRepl`] (with its [`CommandCatalog`]) and [`KeyboardRouter`] pre-populated
/// with every vertical slice across Parameters, Assets, Sketch, Part, Assembly, and Drawing.
pub(crate) fn build_command_runtime() -> (CommandRepl, KeyboardRouter) {
    let mut catalog = CommandCatalog::new();
    let mut router = KeyboardRouter::with_canonical_defaults();
    register_all_slices(&mut catalog, &mut router);
    let mut repl = CommandRepl::new(catalog);
    register_all_tool_factories(&mut repl);
    (repl, router)
}

/// Start an [`InteractiveTool`] directly from any registered vertical slice matching `command_id`.
pub(crate) fn start_slice_tool(
    command_id: &str,
    mode: ToolLaunchMode,
    part_parameters: Option<ParameterSheet>,
) -> Option<Box<dyn InteractiveTool>> {
    for &kind in PartFeatureKind::ALL {
        let slice = PartFeatureSlice::new(kind);
        if matches_slice(&slice, command_id) {
            return match part_parameters {
                Some(params) => Some(slice.start_tool_with_parameters(mode, params)),
                None => slice.start_tool(mode).into_option(),
            };
        }
    }
    for &kind in SketchToolKind::ALL {
        let slice = SketchToolSlice::new(kind);
        if matches_slice(&slice, command_id) {
            return slice.start_tool(mode).into_option();
        }
    }
    start_assembly_or_drawing_tool(command_id, mode)
}

fn start_assembly_or_drawing_tool(
    command_id: &str,
    mode: ToolLaunchMode,
) -> Option<Box<dyn InteractiveTool>> {
    if matches_slice(&CheckForUpdatesSlice, command_id) {
        return CheckForUpdatesSlice.start_tool(mode).into_option();
    }
    if matches!(
        command_id,
        "Surface.Stitch" | "Part.Stitch" | "Stitch" | "stitch"
    ) {
        return Some(crate::standalone_panel_tool::stitch_standalone_tool(mode));
    }
    AssemblyCommandSlice::all()
        .into_iter()
        .find(|s| matches_slice(s, command_id))
        .and_then(|s| s.start_tool(mode).into_option())
        .or_else(|| start_drawing_slice_tool(command_id, mode))
}

fn start_drawing_slice_tool(
    command_id: &str,
    mode: ToolLaunchMode,
) -> Option<Box<dyn InteractiveTool>> {
    DrawingCommandSlice::all()
        .into_iter()
        .find(|s| matches_slice(s, command_id))
        .and_then(|s| s.start_tool(mode).into_option())
}

fn matches_slice<S: CommandSlice>(slice: &S, command_id: &str) -> bool {
    slice
        .command_descriptor()
        .into_option()
        .is_some_and(|desc| desc.id.eq_ignore_ascii_case(command_id))
}

fn register_all_slices(catalog: &mut CommandCatalog, router: &mut KeyboardRouter) {
    register_one(catalog, router, &ManageParametersSlice);
    register_one(catalog, router, &CheckForUpdatesSlice);
    for slice in AssetCommandSlice::all() {
        register_one(catalog, router, &slice);
    }
    let _ = SketchToolSlice::register_slices(catalog);
    let _ = SketchToolSlice::register_bindings(router);
    for &kind in SketchConstraintKind::ALL {
        register_one(catalog, router, &SketchConstraintSlice::new(kind));
    }
    let _ = PartFeatureSlice::register_slices(catalog);
    let _ = PartFeatureSlice::register_bindings(router);
    register_one(catalog, router, &StitchSurfaceSlice);
    register_assembly_and_drawing(catalog, router);
}

fn register_assembly_and_drawing(catalog: &mut CommandCatalog, router: &mut KeyboardRouter) {
    for slice in AssemblyCommandSlice::all() {
        register_one(catalog, router, &slice);
    }
    for slice in DrawingCommandSlice::all() {
        register_one(catalog, router, &slice);
    }
}

fn register_one<S: CommandSlice>(
    catalog: &mut CommandCatalog,
    router: &mut KeyboardRouter,
    slice: &S,
) {
    let _ = catalog.register_slice(slice);
    let _ = router.register_slice(slice);
}

fn register_all_tool_factories(repl: &mut CommandRepl) {
    register_slice_factory(repl, CheckForUpdatesSlice);
    register_slice_factory(repl, StitchSurfaceSlice);
    SketchToolSlice::register_tool_factories(repl);
    PartFeatureSlice::register_tool_factories(repl);
    for slice in AssemblyCommandSlice::all() {
        register_slice_factory(repl, slice);
    }
    for slice in DrawingCommandSlice::all() {
        register_slice_factory(repl, slice);
    }
}

fn register_slice_factory<S: CommandSlice + Copy + 'static>(repl: &mut CommandRepl, slice: S) {
    let Some(desc) = slice.command_descriptor().into_option() else {
        return;
    };
    if slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .is_some()
    {
        repl.register_tool_factory(desc.id, move || {
            slice
                .start_tool(ToolLaunchMode::Create)
                .into_option()
                .expect("slice factory provides an InteractiveTool")
        });
    }
}
