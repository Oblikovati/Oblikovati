// SPDX-License-Identifier: GPL-2.0-only
//! Unified vertical-slice registration into `CommandCatalog`, `CommandRepl`, and `KeyboardRouter`.

use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_assets::AssetCommandSlice;
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, CommandSlice, KeyboardRouter, ToolLaunchMode,
};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_parameters::ManageParametersSlice;
use oblikovati_part::PartFeatureSlice;
use oblikovati_sketch::{SketchConstraintKind, SketchConstraintSlice, SketchToolSlice};

/// Build a [`CommandRepl`] (with its [`CommandCatalog`]) and [`KeyboardRouter`] pre-populated
/// with every vertical slice across Parameters, Assets, Sketch, Part, Assembly, and Drawing.
pub(crate) fn build_command_runtime() -> (CommandRepl, KeyboardRouter) {
    let mut catalog = CommandCatalog::new();
    let mut router = KeyboardRouter::new();
    register_all_slices(&mut catalog, &mut router);
    let mut repl = CommandRepl::new(catalog);
    register_all_tool_factories(&mut repl);
    (repl, router)
}

fn register_all_slices(catalog: &mut CommandCatalog, router: &mut KeyboardRouter) {
    register_one(catalog, router, &ManageParametersSlice);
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
