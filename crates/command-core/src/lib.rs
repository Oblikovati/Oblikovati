// SPDX-License-Identifier: GPL-2.0-only
//! Headless Oblikovati command, keyboard routing, Command Bar REPL, and vertical-slice spine.
//! Zero `imgui`, `vulkan`, or OS windowing dependencies.

mod catalog;
mod cmdline;
mod keymap;
mod marking_menu;
mod panel;
#[cfg(test)]
mod panel_tests;
mod repl;
mod router;
mod slice;
mod tool;

pub use catalog::{
    CATALOG_WIRE_METHODS, CatalogState, CommandAvailability, CommandCatalog, CommandDescriptor,
    CommandError, CommandExecution, MAX_INLINE_SVG_BYTES, validate_command_id,
};
pub use cmdline::{
    CommandCategory, CommandContext, CommandCoord, CommandLineEntry, CommandScrollback,
    CommandSeverity, CommandSpec, CommandSubmission, CommandToken, CommandVocabulary,
    CommandWindowState, match_keyword, parse_coord, parse_distance, tokenize_line,
};
pub use keymap::{
    ChordMatchOutcome, ChordSequenceMatcher, DEFAULT_CHORD_TIMEOUT, Keymap, KeymapAction,
    KeymapContext, KeymapPreferenceAccess, KeymapPreferences, PhysicalKey, format_chord,
    parse_chord,
};
pub use marking_menu::{
    MarkingMenuDisplay, MarkingMenuOverflow, MarkingMenuPreferenceAccess, MarkingMenuStyle,
    MarkingMenus,
};
pub use panel::{
    CustomViewId, PanelControlSpec, PanelLifecycleActions, PanelPreset, PanelSection, PanelValue,
    PropertyPanelSpec, SelectorKind, collect_selected_tags,
};
pub use repl::{CommandRepl, REPL_WIRE_METHOD, ToolFactory};
pub use router::{
    BindableOperation, BindingError, BindingScope, KeyInputEvent, KeyModifiers, KeyboardRouter,
    RouteDecision, RouterContext, ShortcutChord, TriggerMode, is_dimension_input_key,
    is_modifier_key, is_printable_key,
};
pub use slice::{
    CommandBarGrammar, CommandSlice, FeatureSlice, RecipeCodec, Surface, ToolLaunchMode,
    WireDispatchFn, WireEndpoint, WireHandler,
};
pub use tool::{InteractiveTool, ToolPick, ToolStepOutcome};
