// SPDX-License-Identifier: GPL-2.0-only
//! Unified vertical-slice registration into `CommandCatalog`, `CommandRepl`, and `KeyboardRouter`.

use crate::{
    update_slice::CheckForUpdatesSlice, workspace_sketch_clipboard::register_paste_key,
    workspace_sketch_window::register_select_all_key,
};
use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_assets::AssetCommandSlice;
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, CommandSlice, InteractiveTool, KeyboardRouter, Keymap,
    ToolLaunchMode,
};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_parameters::{ManageParametersSlice, ParameterSheet};
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
use oblikovati_sketch::{
    SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice,
};

/// The commands and the keys of all slices.
pub(crate) struct CommandRuntime {
    pub(crate) repl: CommandRepl,
    pub(crate) router: KeyboardRouter,
    pub(crate) keymap: Keymap,
    /// Each refused registration. The other commands work, thus the user must see what is missing.
    pub(crate) problems: Vec<String>,
}

/// Build a [`CommandRepl`] (with its [`CommandCatalog`]) and [`KeyboardRouter`] pre-populated
/// with every vertical slice across Parameters, Assets, Sketch, Part, Assembly, and Drawing.
pub(crate) fn build_command_runtime() -> CommandRuntime {
    let mut registry = SliceRegistry::default();
    registry.register_all();
    let keymap = Keymap::of_router(&registry.router);
    let keymap = registry.accept("shortcut list", keymap).unwrap_or_default();
    let mut repl = CommandRepl::new(registry.catalog);
    register_all_tool_factories(&mut repl);
    CommandRuntime {
        repl,
        router: registry.router,
        keymap,
        problems: registry.problems,
    }
}

/// Start an [`InteractiveTool`] directly from any registered vertical slice matching `command_id`.
pub(crate) fn start_slice_tool(
    command_id: &str,
    mode: ToolLaunchMode,
    part_parameters: Option<ParameterSheet>,
) -> Option<Box<dyn InteractiveTool>> {
    if let Some(tool) = start_part_slice_tool(command_id, mode, part_parameters) {
        return Some(tool);
    }
    if let Some(tool) = start_sketch_slice_tool(command_id, mode) {
        return Some(tool);
    }
    if let Some(tool) = SketchToolSlice::start_sketch3d_tool(command_id, mode) {
        return Some(tool);
    }
    start_assembly_or_drawing_tool(command_id, mode)
}

fn start_part_slice_tool(
    command_id: &str,
    mode: ToolLaunchMode,
    part_parameters: Option<ParameterSheet>,
) -> Option<Box<dyn InteractiveTool>> {
    let slice = PartFeatureKind::ALL
        .iter()
        .map(|&kind| PartFeatureSlice::new(kind))
        .find(|s| matches_slice(s, command_id))?;
    match part_parameters {
        Some(params) => Some(slice.start_tool_with_parameters(mode, params)),
        None => slice.start_tool(mode).into_option(),
    }
}

fn start_sketch_slice_tool(
    command_id: &str,
    mode: ToolLaunchMode,
) -> Option<Box<dyn InteractiveTool>> {
    SketchToolKind::ALL
        .iter()
        .map(|&kind| SketchToolSlice::new(kind))
        .find(|s| matches_slice(s, command_id))
        .and_then(|s| s.start_tool(mode).into_option())
        .or_else(|| start_constraint_tool(command_id, mode))
}

fn start_constraint_tool(
    command_id: &str,
    mode: ToolLaunchMode,
) -> Option<Box<dyn InteractiveTool>> {
    SketchConstraintKind::ALL
        .iter()
        .map(|&kind| SketchConstraintSlice::new(kind))
        .find(|s| matches_slice(s, command_id))
        .and_then(|s| s.start_tool(mode).into_option())
}

fn start_assembly_or_drawing_tool(
    command_id: &str,
    mode: ToolLaunchMode,
) -> Option<Box<dyn InteractiveTool>> {
    if matches_slice(&CheckForUpdatesSlice, command_id) {
        return CheckForUpdatesSlice.start_tool(mode).into_option();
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

/// Registers the slices one by one, and keeps the reason of each refusal.
struct SliceRegistry {
    catalog: CommandCatalog,
    router: KeyboardRouter,
    problems: Vec<String>,
}

impl Default for SliceRegistry {
    fn default() -> Self {
        Self {
            catalog: CommandCatalog::new(),
            router: KeyboardRouter::with_canonical_defaults(),
            problems: Vec::new(),
        }
    }
}

impl SliceRegistry {
    fn register_all(&mut self) {
        self.register(&ManageParametersSlice);
        self.register(&CheckForUpdatesSlice);
        self.register_each(AssetCommandSlice::all());
        let sketch = SketchToolSlice::register_slices(&mut self.catalog);
        self.accept("sketch commands", sketch);
        let sketch = SketchToolSlice::register_bindings(&mut self.router);
        self.accept("sketch keys", sketch);
        let keys = register_paste_key(&mut self.router);
        let keys = keys.and_then(|()| register_select_all_key(&mut self.router));
        self.accept("sketch selection keys", keys);
        let part = PartFeatureSlice::register_slices(&mut self.catalog);
        self.accept("part commands", part);
        let part = PartFeatureSlice::register_bindings(&mut self.router);
        self.accept("part keys", part);
        self.register_each(AssemblyCommandSlice::all());
        self.register_each(DrawingCommandSlice::all());
        self.catalog
            .seed_missing_defaults_matching(|id| !UNIMPLEMENTED_VOCABULARY_COMMANDS.contains(&id));
    }

    fn register_each<S: CommandSlice>(&mut self, slices: impl IntoIterator<Item = S>) {
        for slice in slices {
            self.register(&slice);
        }
    }

    fn register<S: CommandSlice>(&mut self, slice: &S) {
        let command = self.catalog.register_slice(slice);
        self.accept("command", command);
        let keys = self.router.register_slice(slice);
        self.accept("keys of a command", keys);
    }

    fn accept<T, E: std::fmt::Display>(&mut self, what: &str, done: Result<T, E>) -> Option<T> {
        done.map_err(|cause| self.problems.push(format!("{what} not available: {cause}")))
            .ok()
    }
}

fn register_all_tool_factories(repl: &mut CommandRepl) {
    register_slice_factory(repl, CheckForUpdatesSlice);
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

/// `CommandVocabulary` entries that do not yet have a live handler in this version.
/// They remain in the Command Manual vocabulary, but are excluded from the live `Workspace`
/// catalog so they are not advertised as enabled or executed as silent no-ops (#4395).
const UNIMPLEMENTED_VOCABULARY_COMMANDS: &[&str] = &[
    "Assembly.CaptureLOD",
    "Assembly.CapturePosition",
    "Assembly.CaptureView",
    "Assembly.ContactEnable",
    "Assembly.ContactSet",
    "Assembly.Custom",
    "Assembly.Drive",
    "Assembly.GripSnap",
    "Assembly.Interference",
    "Assembly.NewModelState",
    "Assembly.RotateRotate",
    "Assembly.RotateTranslate",
    "Assembly.Symmetry",
    "Assembly.Transitional",
    "Assembly.TranslateTranslate",
    "Create.Grill",
    "Drawing.DeleteSheet",
    "Drawing.DraftingStandard",
    "Drawing.ExportDXF",
    "Drawing.ModelReference",
    "GetStarted.NewSheetMetalPart",
    "Help.CommandManual",
    "Manage.Derive",
    "Manage.ScriptConsole",
    "Manage.Shrinkwrap",
    "Mesh.Place",
    "Modify.Boss",
    "Modify.CircularPattern",
    "Modify.FaceOffset",
    "Modify.Hull",
    "Modify.Mirror",
    "Modify.MoveFace",
    "Modify.RectangularPattern",
    "Mold.CoreCavity",
    "SheetMetal.Bend",
    "SheetMetal.ContourFlange",
    "SheetMetal.ContourRoll",
    "SheetMetal.Convert",
    "SheetMetal.Corner",
    "SheetMetal.CornerSeam",
    "SheetMetal.CosmeticBend",
    "SheetMetal.CreateFlatPattern",
    "SheetMetal.Cut",
    "SheetMetal.Face",
    "SheetMetal.Flange",
    "SheetMetal.Fold",
    "SheetMetal.Hem",
    "SheetMetal.Lip",
    "SheetMetal.LoftedFlange",
    "SheetMetal.Punch",
    "SheetMetal.Refold",
    "SheetMetal.Rip",
    "SheetMetal.Style",
    "Surface.BendDeform",
    "Surface.CenterPivot",
    "Surface.ConstructionPlane",
    "Surface.LatticeFfd",
    "Surface.LocalAxes",
    "Surface.MidSurface",
    "Surface.Primitive.Cone",
    "Surface.Primitive.Cube",
    "Surface.Primitive.Cylinder",
    "Surface.Primitive.Plane",
    "Surface.StretchDeform",
    "Surface.SubD",
    "Surface.TaperDeform",
    "Surface.ToggleConstructionPlane",
    "Surface.TwistDeform",
    "View.Illustration",
    "View.NamedViews",
    "View.Realistic",
    "View.TechnicalIllustration",
    "View.ViewCube",
    "View.Watercolor",
    "WorkPlane.ThreePoints",
];

#[cfg(test)]
mod tests;
