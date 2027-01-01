// SPDX-License-Identifier: GPL-2.0-only
//! Owned Dear ImGui frames for the application viewport draw boundary.
mod accessibility;
mod accessible_controls;
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
mod wasm_c_abi;
pub use accessibility::{
    GuiAccessibleFocus, GuiAccessibleRole, GuiAccessibleWidget, GuiClosePrompt,
    GuiClosePromptButton, GuiClosePromptChoice,
};
mod activity;
pub mod addin_ui;
mod application;
mod application_exports;
mod context_lease;
#[cfg(test)]
#[allow(dead_code)]
mod test_context;
pub use application_exports::*;
mod appearance_choice;
mod asset_choice;
pub use asset_choice::{GuiAppearancePreview, GuiAssetChoice, GuiAssetLibrary, GuiMaterialData};
mod browser;
pub use browser::{
    GuiAssemblyFeature, GuiAssemblyFeatureChoice, GuiBrowserBlockInstance, GuiBrowserBody,
    GuiBrowserCurveOnFace, GuiBrowserEquationCurve, GuiBrowserFeature, GuiBrowserGroup,
    GuiBrowserImage, GuiBrowserKind, GuiBrowserLayer, GuiBrowserOccurrence,
    GuiBrowserProjected2dSketch, GuiBrowserProjectedCurve, GuiBrowserRelationship, GuiBrowserRow,
    GuiBrowserSilhouetteCurve, GuiBrowserSketch, GuiBrowserSketchPattern, GuiComponentPattern,
    GuiEditedLevel, GuiFoundRow, GuiJointGuards, GuiMaterialChoice, GuiModelBrowser,
    GuiOccurrencePath, GuiPartSelectOther, GuiPatternChoice, GuiPatternElement, GuiRelatedFeatures,
    GuiRelationshipChoice, GuiRelationshipId,
};
mod clipboard;
pub use activity::GuiFrameActivity;
pub use clipboard::GuiClipboard;
mod chrome;
mod color_scheme_state;
mod commands;
#[allow(unsafe_code)]
mod context_owner;
mod dockable_lifecycle;
mod dockable_window;
mod document_tabs;
mod engine;
mod files;
mod frame_keys;
mod history_browser;
mod input;
mod loading_modal;
mod name_pattern;
pub use loading_modal::GuiDocumentLoadingState;
pub use name_pattern::{has_wildcard, matches_name};
mod parameter_drafts;
mod parameter_panel;
mod parameter_snapshot;
pub use {parameter_drafts::*, parameter_panel::*, parameter_snapshot::*};
mod parameters;
mod ribbon;
mod ribbon_command_layout;
mod ribbon_fit;
mod ribbon_key_tips;
mod ribbon_list_scroll;
mod ribbon_panel_contents;
mod ribbon_panels;
mod ribbon_split;
mod selection_filter;
pub use selection_filter::{GuiSelectionFilter, GuiSelectionFilterEntry, GuiSelectionKind};
mod sketch;
pub use sketch::{
    constraint_glyphs::{GuiConstraintGlyph, GuiSketchMark},
    dimension_edit::{GuiDimensionEdit, GuiDimensionValue, GuiDimensionValueRequest},
    selection_window::GuiSelectionWindow,
};
mod projection_flyout;
mod sketch_flyouts;
mod sketch_formats;
mod sketch_tools;
mod snapshot;
mod theme;
pub use color_scheme_state::GuiColorSchemeState;
mod theme_editor;
mod theme_editor_rows;
mod theme_state;
pub use theme_state::GuiThemeState;
#[allow(unsafe_code)]
mod widget_abi;
pub use crate::declarative::view_models::feature::SketchPrismDirection as GuiExtrudeDirection;
pub use application::file_system::utc_date;
pub use application::ribbon_customization::GuiRibbonSettingsStore;
pub use commands::*;
pub use declarative::measure_panel::{GuiMeasureChoice, GuiMeasurePanel};
pub use declarative::operation_dialogs::precise_point::{
    GuiPrecisePoint, GuiSketchTriad, GuiTriadStep,
};
pub use declarative::sketch_pick_cue::{GuiPickCueChoice, GuiSketchPickCue};
pub use engine::{
    GuiFrameEngine, GuiFrameOutput, GuiFrameRequest, GuiWindowAction, GuiWindowControls,
};
pub use input::{GuiInputCapture, GuiInputEvent, GuiKey, GuiModifiers, GuiPointerButton};
pub use oblikovati_viewport::{
    GuiAtlas, GuiBatch, GuiFrame, GuiTextureKey, GuiTextureResources, GuiTextureSource, GuiVertex,
};
pub use sketch_tools::GuiSketchTool;
mod sketch_constraints;
pub use sketch_constraints::GuiSketchConstraint;
mod decimal_comma;
pub use decimal_comma::with_decimal_comma;
mod dimensions;
pub use application::model_browser::feature_properties::{GuiFeatureCondition, GuiFeatureEdit};
mod feature_properties;
pub use dimensions::*;
mod dimension_labels;
pub use dimension_labels::{GuiDimensionLabel, GuiDimensionLabelRole};
mod application_options_ui;
#[cfg(test)]
mod context_parallel_tests;
pub mod declarative;
mod hud_settings_ui;
mod icons;
mod part_options_ui;
mod popup_press;
mod prompts_options_ui;
mod ribbon_advanced_surfacing;
mod ribbon_work_split;
mod sketch_delete;
mod sketch_options_ui;
mod ui_scale;
mod window_frame;
pub use declarative::*;
