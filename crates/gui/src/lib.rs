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
#[cfg(any(test, feature = "test-support"))]
#[allow(dead_code)]
pub mod test_context;
pub use application_exports::*;
mod appearance_choice;
mod asset_choice;
pub use asset_choice::{GuiAppearancePreview, GuiAssetChoice, GuiAssetLibrary, GuiMaterialData};
mod browser;
pub use browser::{
    GuiAssemblyFeature, GuiAssemblyFeatureChoice, GuiBrowserBlockInstance, GuiBrowserBody,
    GuiBrowserCircularPattern, GuiBrowserCurveOnFace, GuiBrowserEquationCurve, GuiBrowserFeature,
    GuiBrowserKind, GuiBrowserLayer, GuiBrowserOccurrence, GuiBrowserProjected2dSketch,
    GuiBrowserProjectedCurve, GuiBrowserRectangularPattern, GuiBrowserRelationship,
    GuiBrowserSilhouetteCurve, GuiBrowserSketch, GuiComponentPattern, GuiEditedLevel,
    GuiJointGuards, GuiMaterialChoice, GuiModelBrowser, GuiOccurrencePath, GuiPartSelectOther,
    GuiPatternChoice, GuiPatternElement, GuiRelationshipChoice, GuiRelationshipId,
};
mod clipboard;
pub use activity::GuiFrameActivity;
pub use clipboard::GuiClipboard;
mod chrome;
mod color_scheme_state;
mod command_ids;
mod commands;
#[allow(unsafe_code)]
mod context_owner;
mod dockable_lifecycle;
mod dockable_window;
mod document_tabs;
pub use sketch::axes::GuiSketchGrid;
mod engine;
mod files;
mod frame_keys;
mod history_browser;
mod input;
mod loading_modal;
pub use loading_modal::GuiDocumentLoadingState;
mod parameter_drafts;
mod parameter_panel;
mod parameter_snapshot;
pub use {parameter_drafts::*, parameter_panel::*, parameter_snapshot::*};
mod parameters;
mod ribbon;
mod ribbon_axis_group;
mod ribbon_command_layout;
mod ribbon_fit;
mod ribbon_key_tips;
mod ribbon_panel_contents;
mod ribbon_panels;
mod ribbon_split;
mod selection_filter;
pub use selection_filter::{GuiSelectionFilter, GuiSelectionFilterEntry, GuiSelectionKind};
mod sketch;
pub use sketch::{
    constraint_glyphs::{GuiConstraintGlyph, GuiSketchMark},
    dimension_edit::{GuiDimensionEdit, GuiDimensionValue, GuiDimensionValueRequest},
};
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
mod model_pick_cue;
pub use input::{GuiInputCapture, GuiInputEvent, GuiKey, GuiModifiers, GuiPointerButton};
pub use oblikovati_viewport::{
    GuiAtlas, GuiBatch, GuiFrame, GuiTextureKey, GuiTextureResources, GuiTextureSource, GuiVertex,
};
pub use sketch_tools::GuiSketchTool;
mod sketch_constraints;
pub use sketch_constraints::GuiSketchConstraint;
mod dimensions;
mod line_choice;
pub use application::model_browser::feature_properties::{GuiFeatureCondition, GuiFeatureEdit};
mod command_search;
mod feature_properties;
pub use dimensions::*;
pub use line_choice::GuiLineChoice;
mod dimension_labels;
pub use dimension_labels::{GuiDimensionLabel, GuiDimensionLabelRole};
#[cfg(test)]
mod context_parallel_tests;
pub mod declarative;
mod icons;
mod move_body_ribbon;
mod part_options_ui;
mod popup_press;
mod prompt_frequency;
mod prompts_options_ui;
mod ribbon_advanced_surfacing;
mod shell_ribbon;
mod sketch_delete;
mod ui_scale;
mod window_frame;
pub use declarative::*;

#[cfg(any(test, feature = "test-support"))]
#[allow(dead_code)]
pub mod test_context_lease;
#[cfg(any(test, feature = "test-support"))]
#[allow(dead_code, unsafe_code)]
pub mod test_drawn_text;
#[cfg(any(test, feature = "test-support"))]
#[allow(dead_code, unsafe_code)]
pub mod test_drawn_windows;
#[cfg(any(test, feature = "test-support"))]
#[allow(dead_code, unsafe_code)]
pub mod test_quick_access_icons;
