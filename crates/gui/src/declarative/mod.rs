// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core`-driven GUI surfaces:
//! generic `PropertyPanelRenderer`, global top-bar `CatalogCommandSearch`,
//! docked `DeclarativeCommandWindow` (`CommandRepl` + `KeyboardRouter`),
//! declarative Ribbon / Quick Access Toolbar / Marking Menu / Customize views,
//! and unified Model Browser feature editing.

pub(crate) mod accessible_capture;
pub(crate) mod accessible_values;
pub(crate) mod accessible_widget;
mod action_rules;
pub(crate) mod addin_menu;
mod addin_panels;
mod alias_notice;
mod assembly_feature_specs;
mod assembly_panel_specs;
pub mod assembly_panels;
mod asset_panel;
mod browser_assembly_features;
pub(crate) mod browser_cameras;
mod browser_component_menu;
mod browser_component_patterns;
pub(crate) mod browser_components;
pub(crate) mod browser_edited_in;
pub(crate) mod browser_layers;
pub(crate) mod browser_locators;
mod browser_relationship_rows;
pub(crate) mod browser_relationship_types;
pub(crate) mod browser_rename_field;
pub(crate) mod browser_representations;
pub(crate) mod browser_representations_dialogs;
pub(crate) mod browser_scans;
mod browser_view_options;
pub mod catalog_chrome;
pub mod catalog_search;
pub(crate) mod command_help;
pub(crate) mod command_illustration;
pub mod command_window;
mod constraint_settings_panel;
mod detached_drawing;
pub(crate) mod disabled_reason;
mod display_options;
mod document_settings_panel;
pub mod drawing_canvas;
pub mod drawing_panels;
pub(crate) mod drawing_sheet;
pub(crate) mod drawing_table_rows;
pub(crate) mod drawing_view_rows;
pub mod engine_host;
mod engine_host_shell;
pub(crate) mod frame_stage;
pub(crate) mod freedom_marks;
pub(crate) mod gizmo_lines;
pub mod icon_bank_cache;
pub(crate) mod in_place_return;
mod line_choice;
mod marking_commands;
pub(crate) mod measure_panel;
pub mod model_browser;
pub(crate) mod model_pick_cue;
pub(crate) mod model_state_table;
pub mod operation_dialogs;
mod overlay_colors;
pub mod panel_presets;
pub mod part_panel_interaction;
mod part_panel_meta;
pub mod part_panels;
pub(crate) mod preview_picture;
pub(crate) mod prompt_frequency;
pub mod property_panel;
mod reference_line;
pub(crate) mod ribbon;
pub(crate) mod row_room;
pub(crate) mod select_other;
mod sheet_box;
pub(crate) mod sheet_canvas;
pub(crate) mod sheet_motion;
pub(crate) mod sheet_text;
mod shell_panel_specs;
pub mod shell_panels;
mod sketch3d_equation;
pub mod sketch3d_interaction;
pub mod sketch3d_panels;
mod sketch_options_panel;
pub(crate) mod sketch_pick_cue;
mod snap_spacing;
pub mod software_update;
pub(crate) mod source_breadcrumb;
pub(crate) mod subdiv_check_window;
pub mod view_models;
mod viewport_legends;
pub(crate) mod window_tiles;

pub use action_rules::{BASE_FEATURE_KIND, drawing_command_needs_model};
pub(crate) use addin_panels::AddInPanels;
pub use assembly_panels::{AssemblyPanelKind, AssemblyViewportAction, AssemblyViewportInteraction};
pub use asset_panel::{ChosenAssets, asset_panel_sections, read_asset_panel};
pub use browser_locators::GuiBrowserLocator;
pub use browser_scans::GuiBrowserScan;
pub use catalog_chrome::{QatEntry, qat_key_tip_for_index};
pub use catalog_search::{CatalogCommandSearch, CatalogSearchMatch};
pub use command_window::DeclarativeCommandWindow;
pub use constraint_settings_panel::{
    ConstraintSettings, fill_constraint_settings, follow_constraint_settings_edit,
    read_constraint_settings,
};
pub use detached_drawing::{GuiDetachedDrawing, GuiDetachedDrawingFrame, GuiDrawingWindowFrame};
pub use document_settings_panel::{
    GuiDocumentSettings, document_settings_pages, read_document_settings,
};
pub use drawing_panels::{
    DrawingCanvasAction, DrawingCanvasInteraction, DrawingPanelKind, DrawingViewHitBox,
};
pub use drawing_sheet::{
    GuiDimensionStyles, GuiDrawingSheet, GuiSelectedTable, GuiSheetMark, GuiSheetMarkShape,
    GuiSheetPick, GuiSheetTool,
};
pub use engine_host::DeclarativeFrameContext;
pub use freedom_marks::GuiFreedomMark;
pub use in_place_return::GuiInPlaceReturns;
pub use line_choice::{GuiLineChoice, GuiOffsetChoice, GuiPatternMenuChoice};
pub use marking_commands::marking_commands;
pub use model_browser::{BrowserFeatureRow, DeclarativeModelBrowser};
pub use model_state_table::{GuiModelStateTable, GuiModelStateTableRequest};
pub use operation_dialogs::appearance::{
    GuiAppearanceAction, GuiAppearanceBrowser, GuiAppearanceEditor, GuiAppearanceWindows,
    GuiMaterial, GuiMaterialAction, GuiMaterialAppearance, GuiMaterialBehavior, GuiMaterialEditor,
    GuiMaterialPhysics, GuiSaveAnswer, GuiTextureEditor,
};
pub use operation_dialogs::bom_window::{
    GuiBillAction, GuiBillExport, GuiBillExportOptions, GuiBillFormat, GuiBillNotice, GuiBillWindow,
};
pub use operation_dialogs::component_creation::types::*;
pub use operation_dialogs::component_properties::{
    GuiComponentMass, GuiComponentProperties, GuiPropertyTab,
};
pub use operation_dialogs::conflict_analysis::{
    GuiAnalysisAction, GuiAnalysisChoices, GuiAnalysisComponent, GuiConflictAnalysis,
};
pub use operation_dialogs::constraint_dialog::{
    GuiConstraintDialogKind, GuiConstraintDialogState, GuiNoticedDimension,
};
pub use operation_dialogs::constraint_visibility::GuiConstraintFilters;
pub use operation_dialogs::copy_window::*;
pub use operation_dialogs::curvature_settings::GuiCurvatureChange;
pub use operation_dialogs::curve_format::{
    GuiCurveFormatAction, GuiCurveFormatWindow, GuiLineTypeRow,
};
pub use operation_dialogs::dimension_properties::{
    GuiDimensionChange, GuiDimensionProperties, GuiDimensionPropertiesChange,
};
pub use operation_dialogs::drawing_prompt::GuiDrawingPrompt;
pub use operation_dialogs::format_text::{
    GuiNewTextPreset, GuiRichText, GuiSketchTextChoice, GuiSketchTextControls, GuiTextChoice,
    GuiTextEdit, GuiTextEditor, GuiTextEmphasis, GuiTextField, GuiTextPresetOrder, GuiTextPresets,
    GuiTextRun,
    path_text::{GuiPathFollow, GuiPathTextAction, GuiPathTextChoice, GuiPathTextWindow},
};
pub use operation_dialogs::image_viewer::{GuiImageChannel, GuiImageView};
pub use operation_dialogs::layout_component::GuiLayoutAnswer;
pub use operation_dialogs::motion_windows::*;
pub use operation_dialogs::pattern_window::*;
pub use operation_dialogs::place_component::GuiPlacementAction;
pub use operation_dialogs::relationship_window::*;
pub use operation_dialogs::section_view::types::*;
pub use operation_dialogs::sheet_notice::{
    CLEAN_UP_TITLE, DELETE_ACTIVE_TITLE, DELETE_CANVASES_TITLE, DELETE_LAYERS_TITLE,
    DELETE_LIGHTS_TITLE, DELETE_MODEL_TITLE, EXPAND_INSTANCES_TITLE, FACTORY_RESET_TITLE,
    LOFT_TIP_TITLE, OPEN_CHECKPOINT_TITLE, OUTDATED_COMPONENT_TITLE, SWEEP_TIP_TITLE,
    notice_command, notice_help,
};
pub use operation_dialogs::simplify_window::*;
pub use operation_dialogs::sketch_doctor::{
    GuiDoctorPage, GuiDoctorStep, GuiDoctorTreatment, GuiSketchDoctor,
};
pub use operation_dialogs::sketch_image::{
    GuiImageProperties, GuiImageTurn, GuiMissingImage, GuiSketchImageAction, GuiSketchImageWindow,
};
pub use operation_dialogs::sketch_import::{
    GuiDrawingImport, GuiPointForm, GuiSketchImportAction, GuiSketchImportPage,
    GuiSketchImportWindow,
};
pub use operation_dialogs::sketch_move::{
    GuiSketchMoveAction, GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage,
    GuiSketchMoveStatus,
};
pub use operation_dialogs::spline_tension::GuiTensionChange;
pub use operation_dialogs::style_editor::{GuiStyleEditor, GuiStyleEditorAction};
pub use operation_dialogs::table_editor::{
    GuiTableAction, GuiTableEditor, GuiTableExport, GuiTableFormat,
};
pub use operation_dialogs::viewport_menu::{GuiMarkingSector, GuiViewportMenu, GuiViewportMenuRow};
pub use overlay_colors::overlay_role_rgba;
pub use part_panels::{PartPanelInteraction, PartPanelKind};
pub use prompt_frequency::{QUESTION_FREQUENCY, question_frequency_view};
pub use property_panel::{
    GenericPropertyPanel, LAST_ANSWER, PropertyPanelEvent, PropertyPanelRenderer, QuantityTool,
};
pub use reference_line::reference_line_view;
pub use sheet_motion::GuiSheetDrag;
pub use shell_panels::{ShellDockEdge, ShellPanelAction, ShellPanelInteraction, ShellPanelKind};
pub(crate) use sketch_options_panel::sketch_application_switches;
pub use sketch_options_panel::{
    DocumentSketchOptions, fill_sketch_options, read_sketch_options, sketch_options_sections,
};
pub use sketch3d_equation::{EQUATION_SYSTEM, equation_in_system};
pub use sketch3d_interaction::{
    Sketch3DPanelInteraction, Sketch3DTriadAxis, Sketch3DTriadDrag, Sketch3DViewportAction,
};
pub use sketch3d_panels::Sketch3DPanelKind;
pub use software_update::{
    DECLARATIVE_SOFTWARE_UPDATE_TITLE, DeclarativeSoftwareUpdate, SoftwareUpdateSnapshot,
};
pub use source_breadcrumb::GuiSourceBreadcrumb;
pub use viewport_legends::GuiViewportLegend;
pub(crate) use viewport_legends::ViewportLegends;
pub use window_tiles::{GuiWindowArrangement, GuiWindowTile};

#[cfg(test)]
mod tests;

use oblikovati_command_core::ShortcutChord;
use oblikovati_foundation::FeatureId;

/// Unified shell event emitted by declarative `command-core` GUI surfaces.
#[derive(Clone, Debug, PartialEq)]
pub enum DeclarativeGuiEvent {
    /// Execute a canonical command ID from Ribbon, QAT, Marking Menu, or Command Search.
    ExecuteCommand(String),
    /// Submit a command line or inline token sequence into `CommandRepl`.
    SubmitCommandLine(String),
    /// Cancel/step back in `CommandRepl` and restore Command Window focus.
    EscapeCommandLine,
    /// Interaction emitted by [`GenericPropertyPanel`].
    PropertyPanel(PropertyPanelEvent),
    /// Unified Model Browser edit (both right-click `"Edit Feature"` and double-click).
    EditFeature(FeatureId),
    /// Pin any catalog command ID to the Quick Access Toolbar.
    PinToQuickAccess(String),
    /// Remove a command ID from the Quick Access Toolbar.
    UnpinFromQuickAccess(String),
    /// Rebind a `BindableOperation` shortcut in Customize.
    RebindOperation {
        operation_id: String,
        chord: Option<ShortcutChord>,
    },
    /// Open the declarative `Software Update` dialog (e.g. from status-bar badge).
    OpenSoftwareUpdate,
    /// Trigger an update manifest check.
    CheckForUpdates,
    /// Download and stage the available verified update artifact.
    DownloadUpdate,
    /// Run the system package manager upgrade via `pkexec` for package-managed Linux origins.
    UpgradeViaPackageManager,
    /// Verify all open documents are clean and hand off to updater on restart.
    ApplyUpdateAndRestart,
    /// What a person did in a panel of an add-in (#4411).
    AddInPanel(oblikovati_command_core::AddInPanelEvent),
}

/// Active domain property panel kinds owned by `EngineDeclarativeDocks`.
#[derive(Default)]
pub(crate) struct ActiveDomainPanels {
    pub(crate) assembly: Option<AssemblyPanelKind>,
    pub(crate) part: Option<PartPanelKind>,
    pub(crate) sketch3d: Option<Sketch3DPanelKind>,
}

/// Grouped declarative dockable panels owned by `GuiFrameEngine` for unified dock lifecycle registration.
pub(crate) struct EngineDeclarativeDocks {
    pub(crate) property_panel: GenericPropertyPanel,
    pub(crate) command_window: DeclarativeCommandWindow,
    pub(crate) model_browser: DeclarativeModelBrowser,
    pub(crate) software_update: DeclarativeSoftwareUpdate,
    pub(crate) measure: measure_panel::MeasureWindow,
    pub(crate) subdiv_check: subdiv_check_window::SubdivCheckWindow,
    pub(crate) show_key_tips: bool,
    pub(crate) shell_panels: ShellPanelInteraction,
    pub(crate) last_committed_shell_spec: Option<oblikovati_command_core::PropertyPanelSpec>,
    pub(crate) last_cancelled_shell_panel: Option<ShellPanelKind>,
    pub(crate) active_panels: ActiveDomainPanels,
    pub(crate) standalone_repl: oblikovati_command_core::CommandRepl,
    pub(crate) pending_events: Vec<DeclarativeGuiEvent>,
    pub(crate) operation_dialogs: operation_dialogs::OperationDialogs,
    pub(crate) addin_panels: addin_panels::AddInPanels,
    pub(crate) viewport_legends: viewport_legends::ViewportLegends,
}

impl EngineDeclarativeDocks {
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.property_panel.register_dockable(registry)?;
        self.operation_dialogs.register_dockable(registry)?;
        self.command_window.register_dockable(registry)?;
        self.model_browser.register_dockable(registry)?;
        self.measure.register_dockable(registry)?;
        self.subdiv_check.register_dockable(registry)?;
        self.software_update.register_dockable(registry)
    }
}
