// SPDX-License-Identifier: GPL-2.0-only
#[path = "engine/input_pace.rs"]
mod input_pace;
#[path = "engine/model_click.rs"]
mod model_click;
#[cfg(test)]
use crate::GuiFrame;
use crate::{
    GuiAtlas, GuiCommandState, GuiInputEvent, GuiShellAction,
    context_owner::{create_owner_context, frame_activity},
    frame_keys::prepare_frame_inputs,
    input::{input_capture, validate_input},
    snapshot::capture_frame,
};
use imgui::{ConfigFlags, Context};
use std::sync::Arc;
#[cfg(test)]
#[path = "engine/browser_menu_tests.rs"]
mod browser_menu_tests;
#[path = "engine/close_prompt_scale.rs"]
mod close_prompt_scale;
#[path = "engine/dock_registration.rs"]
pub(crate) mod dock_registration;
#[path = "engine/dock_tab_actions.rs"]
pub(crate) mod dock_tab_actions;
#[path = "engine/document_name.rs"]
mod document_name;
#[path = "engine/draw_controls.rs"]
mod draw_controls;
#[path = "engine/frame_inputs.rs"]
pub(crate) mod frame_inputs;
#[path = "engine/frame_types.rs"]
mod frame_types;
#[cfg(test)]
#[path = "engine/hud_settings_tests.rs"]
mod hud_settings_tests;
#[cfg(test)]
#[path = "engine/ribbon_list_tests.rs"]
mod ribbon_list_tests;
#[cfg(test)]
#[path = "engine/shell_coverage_boost_tests.rs"]
mod shell_coverage_boost_tests;
#[cfg(test)]
#[path = "engine/shell_coverage_ext_tests.rs"]
mod shell_coverage_ext_tests;
#[cfg(test)]
#[path = "engine/shell_coverage_final2_tests.rs"]
mod shell_coverage_final2_tests;
#[cfg(test)]
#[path = "engine/shell_coverage_final_tests.rs"]
mod shell_coverage_final_tests;
#[cfg(test)]
#[path = "engine/shell_dialogs_tests.rs"]
mod shell_dialogs_tests;
#[cfg(test)]
#[path = "engine/shell_render_tests.rs"]
mod shell_render_tests;
#[path = "engine/template_selection.rs"]
mod template_selection;
#[path = "engine/workspace_layout.rs"]
mod workspace_layout;
pub use frame_types::{GuiFrameOutput, GuiFrameRequest, GuiWindowAction, GuiWindowControls};
#[derive(Default)]
pub(crate) struct EnginePanels {
    pub(crate) dock_lifecycle: crate::dockable_lifecycle::DockRegistry,
    pub(crate) preferences: crate::application_options_ui::GuiScalePreferences,
    pub(crate) metadata: crate::application::document_metadata::MetadataEditor,
    pub(crate) home: crate::application::home_recent_documents::HomeWorkspace,
    pub(crate) plane_selection:
        crate::application::quick_access_toolbar::plane_selection::PlaneSelection,
    pub(crate) selection_filter: crate::selection_filter::SelectionFilterPanel,
    pub(crate) history_browser: crate::history_browser::HistoryBrowser,
    pub(crate) document_files: crate::files::GuiDocumentFiles,
    pub(crate) document_tabs: crate::document_tabs::DocumentTabs,
    pub(crate) theme_editor: crate::theme_editor::GuiThemeEditor,
}

pub(crate) struct EngineFrameState {
    pub(crate) selector_context_gesture: bool,
    pub(crate) pending_extrusion_shortcut: bool,
    /// Actions of typed commands. The next frame handles them as if a button sent them.
    pub(crate) requested_actions: Vec<GuiShellAction>,
    pub(crate) window_frame_interaction: crate::window_frame::FrameInteraction,
    pub(crate) accessible_focus: Option<crate::GuiAccessibleFocus>,
    pub(crate) dimension_value_editor: crate::sketch::dimension_edit::GuiDimensionValueEditor,
    /// A popup was open last frame: Escape closes it, and the frame that opens is already too
    /// late to ask, since Dear ImGui acts on the key as the frame begins.
    pub(crate) popup_was_open: bool,
    pub(crate) workspace_layout_restored: bool,
    /// The documents of the latest frame, for dialogs an owner notice opens between frames.
    pub(crate) known_documents: Vec<oblikovati_api::wire::DocumentInfo>,
    pub(crate) workspaces: crate::application::document_creation::workspaces::DocumentWorkspaces,
    pub(crate) input_pace: input_pace::InputPace,
    /// Modifier state across frames: a modifier and Tab can arrive in different frames.
    pub(crate) modifiers_held: crate::GuiModifiers,
    pub(crate) spatial_sketch: Option<oblikovati_foundation::DocumentSketchId>,
    pub(crate) last_host_center_point: bool,
    #[cfg(test)]
    _test_context_lease: crate::context_lease::ContextLease,
}

impl EngineFrameState {
    fn new(#[cfg(test)] _test_context_lease: crate::context_lease::ContextLease) -> Self {
        Self {
            selector_context_gesture: false,
            pending_extrusion_shortcut: false,
            requested_actions: Vec::new(),
            window_frame_interaction: Default::default(),
            accessible_focus: None,
            dimension_value_editor: Default::default(),
            popup_was_open: false,
            workspace_layout_restored: false,
            known_documents: Vec::new(),
            workspaces: Default::default(),
            input_pace: Default::default(),
            modifiers_held: Default::default(),
            spatial_sketch: None,
            last_host_center_point: false,
            #[cfg(test)]
            _test_context_lease,
        }
    }
}

/// One GUI thread retains the active context for its lifetime; packets contain no borrowed FFI pointers.
/// ```compile_fail
/// fn require_send<T: Send>() {}
/// require_send::<oblikovati_gui::GuiFrameEngine>();
/// ```
pub struct GuiFrameEngine {
    context: Context,
    atlas: GuiAtlas,
    resources: crate::GuiTextureResources,
    icons: crate::icons::GuiIconCache,
    raster_scale: f32,
    pub(crate) command_search: crate::declarative::CatalogCommandSearch,
    pub(crate) quick_access: crate::application::quick_access_toolbar::QuickAccessToolbar,
    parameter_editor: crate::parameters::GuiParameterEditor,
    pub(crate) ribbon: crate::ribbon::DocumentRibbon,
    pub(crate) workspace: crate::application::workspace_layout::WorkspaceLayout,
    pub(crate) orientation: crate::application::viewport_orientation::OrientationControl,
    pub(crate) known_document_type: Option<oblikovati_api::types::DocumentType>,
    pub(crate) declarative: crate::declarative::EngineDeclarativeDocks,
    panels: EnginePanels,
    frame_state: EngineFrameState,
}
type EngineInit = (
    Context,
    GuiAtlas,
    crate::GuiTextureResources,
    crate::icons::GuiIconCache,
    crate::parameters::GuiParameterEditor,
);

impl GuiFrameEngine {
    /// Read the drawings for which the desktop owns secondary windows.
    /// Example: `engine.detached_drawings()` before synchronizing native targets.
    pub fn detached_drawings(&self) -> &[u64] {
        self.panels.document_tabs.detached_drawings()
    }
    /// Restore a drawing tab when its native window closes.
    /// Example: `engine.restore_detached_drawing(drawing_id)` after a native close.
    pub fn restore_detached_drawing(&mut self, drawing: u64) {
        self.panels.document_tabs.restore_detached_drawing(drawing);
    }
    /// Open an extrusion draft for the active part. Example: `engine.request_extrusion()`.
    pub fn request_extrusion(&mut self) {
        self.frame_state.pending_extrusion_shortcut = true;
    }
    /// Do a GUI action at the next frame, for example the panel of a typed command.
    /// Example: `engine.request_action(GuiShellAction::OpenIProperties)`.
    pub fn request_action(&mut self, action: GuiShellAction) {
        self.frame_state.requested_actions.push(action);
    }
    /// Load and save applied ribbon settings through a host store.
    /// Example: `engine.set_ribbon_settings_store(store)?`.
    pub fn set_ribbon_settings_store(
        &mut self,
        store: Box<dyn crate::GuiRibbonSettingsStore>,
    ) -> Result<(), String> {
        self.ribbon.customization.set_store(store)
    }
    /// Create the GUI owner on its UI thread without automatic file I/O; example: `GuiFrameEngine::new()?`.
    pub fn new() -> Result<Self, String> {
        #[cfg(test)]
        let lease = crate::context_lease::acquire();
        let mut context = create_owner_context()?;
        let atlas = configure_owner_context(&mut context)?;
        let resources = crate::GuiTextureResources::new(atlas.clone(), [])?;
        let icons = crate::icons::GuiIconCache::new(atlas.clone())?;
        let parameter_editor = crate::parameters::GuiParameterEditor::new()?;
        let frame_state = EngineFrameState::new(
            #[cfg(test)]
            lease,
        );
        let init = (context, atlas, resources, icons, parameter_editor);
        let mut engine = Self::assemble(init, frame_state);
        dock_registration::register(&mut engine)?;
        Ok(engine)
    }
    fn assemble(init: EngineInit, frame_state: EngineFrameState) -> Self {
        Self {
            context: init.0,
            atlas: init.1,
            resources: init.2,
            icons: init.3,
            raster_scale: 1.,
            command_search: Default::default(),
            quick_access: Default::default(),
            parameter_editor: init.4,
            ribbon: Default::default(),
            workspace: Default::default(),
            orientation: Default::default(),
            known_document_type: None,
            declarative: crate::declarative::EngineDeclarativeDocks::for_engine(),
            panels: Default::default(),
            frame_state,
        }
    }
    /// Apply semantic chrome colours on the GUI thread; example: `engine.apply_theme(library.active())`.
    pub fn apply_theme(&mut self, theme: &oblikovati_command_core::ThemeDefinition) {
        self.icons.set_theme(theme);
        crate::theme::apply_chrome_theme(&mut self.context.style_mut().colors, theme.palette());
    }
    /// Supply the current document parameters to the editor.
    /// Example: `engine.set_parameter_snapshot(Some(snapshot))?`.
    pub fn set_parameter_snapshot(
        &mut self,
        snapshot: Option<crate::GuiParameterSnapshot>,
    ) -> Result<bool, String> {
        self.parameter_editor.set_snapshot(snapshot)
    }
    /// Tell the editor its document before the first frame with that document, thus the editor
    /// takes the rows of a document that was just opened.
    /// Example: `engine.set_parameter_document(Some(document))?` before the snapshot.
    pub fn set_parameter_document(&mut self, document: Option<u64>) -> Result<(), String> {
        self.parameter_editor.synchronize_document(document)
    }
    /// Open the tolerance window for a parameter of the last snapshot.
    /// Example: `engine.edit_parameter_tolerance(document, parameter)?`.
    pub fn edit_parameter_tolerance(
        &mut self,
        document: u64,
        parameter: u64,
    ) -> Result<(), String> {
        self.parameter_editor.edit_tolerance(document, parameter)
    }
    /// Show a parameter metadata error and discard stale rows.
    /// Example: `engine.report_parameter_view_issue(issue)?`.
    pub fn report_parameter_view_issue(&mut self, issue: String) -> Result<bool, String> {
        self.parameter_editor.report_issue(issue)
    }
    /// Show or close the editor for the current document.
    /// Example: `engine.set_parameters_open(true)`.
    pub fn set_parameters_open(&mut self, open: bool) {
        self.parameter_editor.set_open(open);
    }
    /// Report whether the editor needs parameter metadata.
    /// Example: `engine.parameters_open()` before reading parameter rows.
    pub fn parameters_open(&self) -> bool {
        self.parameter_editor.is_open()
    }
    /// Escape closes a part of the Parameters window, and does not cancel the active tool.
    /// Example: `engine.parameters_take_escape()` before the key goes to the tool.
    pub fn parameters_take_escape(&self) -> bool {
        self.parameter_editor.takes_escape()
    }
    /// The next Escape closes the Parameters window itself, not a cell or a list in it.
    /// Example: `engine.parameters_close_on_escape()` before the tool of a field ends too.
    pub fn parameters_close_on_escape(&self) -> bool {
        self.parameter_editor.closes_on_escape()
    }
    /// Request current rows while a tool consumes them. Example: `engine.parameter_metadata_requested()`.
    pub fn parameter_metadata_requested(&self) -> bool {
        self.parameter_editor.needs_snapshot()
    }
    /// Return the outcome of a parameter edit to its control.
    /// Example: `engine.acknowledge_parameter_action(&action, result)`.
    pub fn acknowledge_parameter_action(
        &mut self,
        action: &crate::GuiParameterAction,
        result: Result<(), String>,
    ) {
        self.parameter_editor.acknowledge(action, result);
    }
    /// Check the pending settings before a document write; example: `engine.validate_constraint_settings(action)?`.
    pub fn validate_constraint_settings(
        &self,
        action: &crate::GuiShellAction,
    ) -> Result<(), String> {
        self.panels.preferences.validate_constraint_settings(action)
    }
    /// Return the document settings result; example: `engine.acknowledge_constraint_settings(action, Some(1), Ok(()))`.
    pub fn acknowledge_constraint_settings(
        &mut self,
        action: &crate::GuiShellAction,
        active_document: Option<u64>,
        result: Result<(), String>,
    ) {
        self.panels
            .preferences
            .acknowledge_constraint_settings(action, active_document, result);
    }
    /// Close the Application Options without the edits that are not applied; false when they are
    /// not open. The host uses it for Escape, because Dear ImGui does not get that key.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// assert!(!engine.dismiss_application_options());
    /// ```
    pub fn dismiss_application_options(&mut self) -> bool {
        self.panels.preferences.dismiss()
    }
    /// Press Apply of the Application Options from the keyboard; false when they are not open.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// assert!(!engine.press_apply_of_options());
    /// ```
    pub fn press_apply_of_options(&mut self) -> bool {
        self.panels.preferences.press_apply()
    }
    /// Attach owner-thread clipboard I/O; example: `GuiFrameEngine::with_clipboard(clipboard)?`.
    pub fn with_clipboard(clipboard: crate::GuiClipboard) -> Result<Self, String> {
        let mut owner = Self::new()?;
        owner.context.set_clipboard_backend(clipboard);
        Ok(owner)
    }
    /// Retain the atlas independently of the next UI frame; example: `engine.atlas().clone()` for submission.
    pub fn atlas(&self) -> &GuiAtlas {
        &self.atlas
    }
    /// Retain the exact resource generation; example: `GuiFrameCompiler::with_resources(engine.resources())?`.
    pub fn resources(&self) -> &crate::GuiTextureResources {
        &self.resources
    }
    /// Build controls and copy every draw before returning to the owner.
    /// Example: `engine.frame(&request)?` returns draws, actions, and channel capture requests.
    pub fn frame(&mut self, request: &GuiFrameRequest) -> Result<GuiFrameOutput, String> {
        self.frame_with_context(request, None)
    }
    pub(crate) fn frame_with_context(
        &mut self,
        request: &GuiFrameRequest,
        declarative_ctx: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Result<GuiFrameOutput, String> {
        validate_request(request)?;
        let paced = self.paced_request(request);
        let request = paced.as_ref().unwrap_or(request);
        self.panels.document_files.validate()?;
        self.refresh_font_scale(request)?;
        if self.icons.prepare(request, &self.atlas)? {
            self.ribbon.panels = Default::default();
        }
        self.resources = self.icons.resources.clone();
        let restyled = self.refresh_chrome(request);
        let mut frame = self.draw_controls(request, declarative_ctx)?;
        frame.activity.pending_layout |= restyled;
        frame.activity.queued_input |= self.frame_state.input_pace.waits();
        Ok(frame)
    }
    /// Focus an accessible control; example: `engine.focus_accessible(GuiAccessibleFocus::Frame(0))`.
    pub fn focus_accessible(&mut self, target: crate::GuiAccessibleFocus) {
        self.frame_state.accessible_focus = Some(target);
    }
    /// Answer the active guarded-close prompt; example: `engine.answer_close_prompt(GuiClosePromptChoice::Cancel)`.
    pub fn answer_close_prompt(&mut self, choice: crate::GuiClosePromptChoice) {
        self.panels.document_files.answer_close_prompt(choice);
    }
    /// Request a guarded application exit; example: `engine.request_application_close()`.
    pub fn request_application_close(&mut self) {
        self.panels.document_files.request_application_close();
    }
    /// Open the New document template chooser modal; example: `engine.request_new()`.
    pub fn request_new(&mut self) {
        self.panels.document_files.request_new();
    }
    /// Show a captured window picture in Save As; example: after `CaptureWindowPreview`.
    pub fn receive_window_preview(&mut self, image: crate::GuiPreviewImage) {
        self.panels.document_files.receive_window_preview(image);
    }
    /// Supply an isometric Save As preview for its document.
    /// Example: `engine.receive_isometric_preview(document, image)`.
    pub fn receive_isometric_preview(&mut self, document: u64, image: crate::GuiPreviewImage) {
        self.panels
            .document_files
            .receive_isometric_preview(document, image);
    }
    /// Report a failed preview on the matching Save As dialog.
    /// Example: `engine.reject_isometric_preview(document, cause)`.
    pub fn reject_isometric_preview(&mut self, document: u64, cause: String) {
        self.panels
            .document_files
            .reject_isometric_preview(document, cause);
    }
    /// Restore a rejected dimension draft; example: `engine.reject_dimension_edit(&value, "invalid")`.
    pub fn reject_dimension_edit(&mut self, value: &crate::GuiDimensionValue, cause: &str) {
        self.frame_state.dimension_value_editor.reject(value, cause);
    }
    /// Report a failed Dimension Properties command; example: `engine.reject_dimension_properties("Variable name d63 is already used.")`.
    pub fn reject_dimension_properties(&mut self, _cause: &str) {}
    /// Request a path for the owner's unsaved document without writing it.
    /// Example: `engine.request_save_path(document)?` after a SavePathRequired notice.
    pub fn request_save_path(&mut self, document: u64) -> Result<(), String> {
        let name = self.document_name(document);
        self.panels
            .document_files
            .request_save_path(document, &name, self.known_document_type)
    }
    /// Prompt to exit the active sketch environment before saving.
    pub fn request_save_exit_environment(&mut self, document: u64) {
        self.panels
            .document_files
            .request_save_exit_environment(document);
    }
}
pub(crate) fn configure_owner_context(context: &mut Context) -> Result<GuiAtlas, String> {
    context.set_ini_filename(None);
    context.set_log_filename(None);
    context
        .io_mut()
        .config_flags
        .insert(ConfigFlags::DOCKING_ENABLE | ConfigFlags::NAV_ENABLE_KEYBOARD);
    crate::theme::configure_chrome(context.style_mut())?;
    Ok(crate::ui_scale::rebuild_font_atlas(context, 1.))
}
pub(crate) fn copy_atlas(context: &mut Context) -> GuiAtlas {
    let atlas = context.fonts().build_rgba32_texture();
    let rgba = atlas.data.as_chunks::<4>().0.to_vec();
    GuiAtlas {
        extent: [atlas.width, atlas.height],
        rgba: Arc::new(rgba),
    }
}
fn validate_request(request: &GuiFrameRequest) -> Result<(), String> {
    if !valid_frame_scalars(request) {
        return Err(format!(
            "GUI request {request:?}: expected positive finite extent, scale, and elapsed time"
        ));
    }
    validate_logical_inputs(request)?;
    crate::ui_scale::font_raster_scale(request)?;
    request.commands.validate()?;
    validate_request_status(request.status.as_deref())?;
    for event in &request.events {
        validate_input(event, request.layout_scale())?;
    }
    Ok(())
}

fn validate_request_status(status: Option<&str>) -> Result<(), String> {
    if status.is_some_and(|text| text.contains('\0')) {
        return Err(format!("GUI status {status:?}: expected text without NUL"));
    }
    Ok(())
}
fn valid_frame_scalars(request: &GuiFrameRequest) -> bool {
    !request.extent.contains(&0)
        && request.delta_seconds.is_finite()
        && request.delta_seconds > 0.
        && request
            .framebuffer_scale
            .iter()
            .all(|value| value.is_finite() && *value > 0.)
}
fn validate_logical_inputs(request: &GuiFrameRequest) -> Result<(), String> {
    for axis in 0..2 {
        let scale = request.layout_scale()[axis];
        let size = request.extent[axis] as f32 / scale;
        if !size.is_finite() || size <= 0. {
            return Err(format!(
                "GUI request {request:?}: expected positive finite logical extent"
            ));
        }
    }
    Ok(())
}
#[path = "engine_resources.rs"]
mod resources;
