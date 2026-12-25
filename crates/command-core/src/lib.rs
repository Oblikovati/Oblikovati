// SPDX-License-Identifier: GPL-2.0-only
//! Headless Oblikovati command, keyboard routing, Command Bar REPL, and vertical-slice spine.
//! Zero `imgui`, `vulkan`, or OS windowing dependencies.

mod addin_panels;
mod application_options;
mod application_prompts;
mod bill;
mod catalog;
mod cmdline;
mod color_scheme;
mod curvature_look;
mod keymap;
mod marking_menu;
mod origin_visibility;
mod panel;
mod panel_presets;
#[cfg(test)]
mod panel_tests;
mod repl;
mod router;
mod sketch_annotation;
mod sketch_palette;
mod sketch_render;
mod sketch_selection;
#[cfg(test)]
mod sketch_selection_tests;
mod slice;
mod surface_form;
mod theme;
mod tool;
mod ui_scale;
#[cfg(test)]
use serde_json as _;

pub use addin_panels::{AddInControlId, AddInModalAction, AddInPanelEvent, AddInPanelSpecs};
pub use application_options::{
    PartApplicationOptions, PartPreferenceAccess, SketchApplicationOptions, SketchPreferenceAccess,
    default_sketch_settings,
};
pub use application_prompts::{
    ApplicationPrompt, PromptFrequency, PromptPreferenceAccess, PromptPreferences,
};
pub use bill::{BillChange, BillComponent, BillRow, BillTable, BillView, BillViewSettings};
pub use catalog::{
    CATALOG_WIRE_METHODS, CatalogState, CommandAvailability, CommandCatalog, CommandDescriptor,
    CommandError, validate_command_id,
};
pub use cmdline::{
    CommandCoord, CommandLineEntry, CommandSeverity, CommandToken, CommandVocabulary, parse_coord,
    tokenize_line,
};
pub use color_scheme::{ColorScheme, ColorSchemeRegistry};
pub use curvature_look::CurvatureCombLook;
pub use keymap::{Keymap, KeymapPreferenceAccess, KeymapPreferences, PhysicalKey};
pub use marking_menu::{
    MarkingMenuDisplay, MarkingMenuOverflow, MarkingMenuPreferenceAccess, MarkingMenuStyle,
    MarkingMenus,
};
pub use origin_visibility::{OriginItem, OriginVisibility};
pub use panel::{
    CustomViewId, PanelControlSpec, PanelLifecycleActions, PanelSection, PanelValue,
    PropertyPanelSpec, SelectorKind, collect_selected_tags,
};
pub use panel_presets::{
    FirstSettings, PanelPresets, PanelSettings, PresetAction, PresetOrder, PresetRow, PresetValue,
    panel_settings,
};
pub use repl::{CommandRepl, REPL_WIRE_METHOD};
pub use router::{
    BindableOperation, BindingError, BindingScope, KeyInputEvent, KeyModifiers, KeyboardRouter,
    RouteDecision, RouterContext, ShortcutChord, TriggerMode,
};
pub use sketch_annotation::{SketchAnnotation, SketchDimensionLabel};
pub use sketch_render::{
    SketchLineStyle, SketchOverlayPalette, SketchOverlaySampler, SketchPointStyle,
    SketchRenderBatch, SketchRenderDecline, SketchRenderItem, SketchRenderPlane,
    SketchRenderPrimitive, WrappedCylinderFrame,
};
pub use sketch_selection::ViewportSketchSelection;
pub use slice::{
    CommandBarGrammar, CommandSlice, FeatureSlice, RecipeCodec, Surface, ToolLaunchMode,
    WireDispatchFn, WireEndpoint,
};
pub use surface_form::{
    AppearanceEditing, AppearanceRow, PreviewLight, PreviewScene, SurfaceControl, SurfaceField,
    SurfaceInformation, SurfaceNumber, SurfacePicture, SurfaceSection, SurfaceValue,
};
pub use theme::{ThemeDefinition, ThemeLibrary, ThemePalette, theme_tokens};
pub use tool::{InteractiveTool, SketchPickCheck, ToolPick, ToolStepOutcome};
pub use ui_scale::{UiScaleOptions, UiScalePreferenceAccess};
