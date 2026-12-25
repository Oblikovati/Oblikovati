// SPDX-License-Identifier: GPL-2.0-only
use super::{
    frame_inputs::{close_menu_level, sketch_activation},
    *,
};
#[path = "feature_actions.rs"]
pub(super) mod feature_actions;
impl GuiFrameEngine {
    pub(super) fn draw_controls(
        &mut self,
        request: &GuiFrameRequest,
        declarative_ctx: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Result<GuiFrameOutput, String> {
        let doc = request.commands.document;
        self.parameter_editor.synchronize_document(doc)?;
        let seed_asset_dock = self.prepare_workspace_frame(&request.commands);
        let keys = self.prepare_control_inputs(request);
        self.sync_tool_visibility(&request.commands);
        let was_open = self.workspace.tool_visibility;
        let mut selected = std::mem::take(&mut self.requested_actions);
        self.prepare_dock_owners(&request.commands, &mut selected);
        let ptr = workspace_layout::workspace_pointer(&self.context, request);
        crate::widget_abi::prepare_dock_hit_test(ptr);
        let accessible_capture = crate::accessibility::begin_frame_capture();
        let ui = self.context.frame();
        close_menu_level(ui, request, self.popup_was_open);
        self.dock_lifecycle.reconcile_native_tabs(ui)?;
        self.workspace.sync_origin_document(doc);
        self.workspace.draw_origin_items(ui, request);
        self.document_files.home_in_front = self.home.active;
        let home_was_active = self.home.active;
        // The selector can close before the same gesture releases over the viewport.
        if ui.is_mouse_clicked(imgui::MouseButton::Right) {
            self.selector_context_gesture = self.ribbon.display.selector_open;
        }
        let selector_context_gesture = self.selector_context_gesture;
        self.selector_context_gesture &= ui.is_mouse_down(imgui::MouseButton::Right);
        self.ribbon.panels.command_panel = self.declarative.property_panel.bounds();
        let band_height = crate::chrome::ribbon_band(
            ui,
            request,
            crate::chrome::RibbonDrawOwners {
                home_active: self.home.active,
                icons: &self.icons.presentation,
                ribbon: &mut self.ribbon,
                parameters: &mut self.parameter_editor,
                files: &mut self.document_files,
                theme_editor: &mut self.theme_editor,
                preferences: &mut self.preferences,
                workspace: &mut self.workspace,
                quick_access: &mut self.quick_access,
                command_search: &mut self.command_search,
                plane_selection_active: self.plane_selection.active,
            },
            &mut selected,
        );
        let visibility = self.workspace.tool_visibility;
        selected.extend(crate::GuiAppearanceAction::toggled(
            was_open.appearance,
            visibility.appearance,
        ));
        selected.extend(
            crate::ShellPanelKind::MaterialAppearanceBrowser
                .toggled(was_open.material, visibility.material),
        );
        self.parameter_editor.set_open(visibility.parameters);
        self.selection_filter.set_open(visibility.selection_filter);
        self.history_browser.set_open(visibility.history);
        let command_window = &mut self.declarative.command_window;
        command_window.set_open(visibility.command_window);
        let focus = self.accessible_focus.take();
        if let Some(crate::GuiAccessibleFocus::ClosePrompt(choice)) = focus {
            self.document_files.focus_close_prompt(choice);
        }
        let (window_action, window_controls) = crate::window_frame::draw(
            ui,
            request,
            crate::chrome::application_bar_height(&self.icons.presentation),
            &mut selected,
            &mut self.window_frame_interaction,
            super::frame_inputs::frame_focus(focus),
        );
        if std::mem::take(&mut self.pending_extrusion_shortcut) {
            selected.push(GuiShellAction::OpenExtrude);
        }
        apply_quick_access(
            &mut self.quick_access,
            &mut self.document_files,
            (&mut self.plane_selection, &mut self.workspace),
            (&mut self.parameter_editor, &request.commands),
            &mut selected,
        );
        let prompt = super::frame_inputs::status_prompt((&self.workspaces, &self.parameter_editor));
        let alias = self.declarative.command_window.typed_alias();
        let alias = alias.map(str::to_owned);
        super::frame_inputs::draw_status_and_update_triggers(
            ui,
            request,
            home_was_active,
            (alias.as_deref(), prompt),
            &self.workspace,
            &mut self.declarative,
            &mut self.document_files,
        );
        self.workspace
            .sync_before_docking(&request.commands, home_was_active);
        self.dock_lifecycle.reconcile_native_tabs(ui)?;
        let logical =
            std::array::from_fn(|axis| request.extent[axis] as f32 / request.layout_scale()[axis]);
        let whole_area = crate::application::workspace_docking::draw(
            ui,
            self.workspace.outer_area(logical, band_height),
            &mut self.workspace,
            logical,
            band_height,
            seed_asset_dock,
        );
        let area =
            self.document_tabs
                .place_windows(whole_area, &request.commands, self.home.active);
        let dimension_positions = self
            .workspace
            .object_visibility
            .dimension_positions(ui, request, area);
        let sketch_marks = crate::sketch::draw_viewport_overlays(ui, request, &dimension_positions);
        self.document_tabs.previews.synchronize(&request.commands);
        self.document_tabs.panel(
            ui,
            request,
            &self.workspace,
            (whole_area, &self.icons.presentation),
            &mut self.home,
            &mut selected,
        );
        let opened = super::frame_inputs::draw_utility_panels(
            ui,
            &request.commands,
            (
                &mut self.metadata,
                &mut self.history_browser,
                &mut self.selection_filter,
            ),
            &mut selected,
        );
        if let Some(window) = opened {
            self.declarative.operation_dialogs.open(window);
        }
        self.ribbon.draw_aux_docks(
            ui,
            request,
            (band_height, (!self.home.active).then_some(whole_area)),
            &mut selected,
        );
        let parameter_actions = self.parameter_editor.panel(ui);
        self.workspace
            .panels
            .record_status(request.status.as_deref());
        self.workspace.view_clicks_taken = self.orientation.owns_view_clicks();
        self.workspace.browser_panel(
            ui,
            &request.commands,
            (area, &self.icons.presentation),
            selector_context_gesture,
            &mut selected,
        );
        if !self.home.active {
            if let Some(zoom) = self.ribbon.customization.pending_zoom.take() {
                self.orientation.run_zoom(zoom, request, &mut selected);
            }
            self.orientation.panel(
                ui,
                &self.icons.presentation,
                request,
                area,
                &mut selected,
                crate::application::viewport_orientation::ViewControlVisibility {
                    cube: self.workspace.view_cube_visible,
                    navigation: self.workspace.navigation_bar_visible,
                },
            );
        } else {
            self.orientation.set_suspended(true);
        }
        let detached = self.document_tabs.is_detached(request.commands.document);
        if !self.home.active {
            self.workspaces
                .panel(ui, &request.commands, area, detached, &mut selected);
        }
        self.document_tabs
            .tiles
            .panel(ui, &request.commands, &mut selected);
        self.plane_selection
            .take_browser_choice(&mut self.workspace, &mut selected);
        self.plane_selection.panel(
            ui,
            &request.commands,
            request.layout_scale(),
            area,
            &mut selected,
        );
        self.document_tabs.previews.showing = workspace_front(request, area, self.home.active);
        self.document_tabs.previews.showing_document =
            request.commands.document.filter(|_| !self.home.active);
        if !self.home.active {
            crate::declarative::select_other::draw(ui, &request.commands, area, &mut selected);
            crate::declarative::sketch_pick_cue::draw(ui, request, &mut selected);
            self.declarative
                .measure
                .draw(ui, &request.commands, area, &mut selected);
            self.workspace.selection_toolbar(ui, request, &mut selected);
        }
        let (icons, commands) = (&self.icons.presentation, &request.commands);
        self.home.panel(ui, commands, area, &mut selected, icons);
        if let Some(path) = apply_home_requests(&mut self.home, &mut self.document_files) {
            self.document_tabs.menu.properties.request_file(&path);
        }
        self.document_files
            .panel(ui, commands, &mut selected, icons);
        self.preferences
            .panel(ui, commands, &mut selected, self.home.active, icons);
        let interface = (&self.quick_access, &self.workspace);
        self.ribbon
            .customization_panel(ui, commands, &mut selected, interface, false);
        self.dimension_value_editor
            .panel(ui, request, &dimension_positions, &mut selected);
        crate::sketch_delete::key(ui, commands, &self.home, &mut self.workspace, &mut selected);
        crate::application::document_tabs::document_keys(
            ui,
            keys.switch_document,
            self.home.active,
            &request.commands,
            &mut selected,
        );
        self.workspace
            .switcher
            .panel(ui, &request.commands, &mut selected);
        let (doc_files, prefs, doc_tabs) = (
            &mut self.document_files,
            &mut self.preferences,
            &mut self.document_tabs,
        );
        let (ws, params, sel, hist) = (
            &mut self.workspace,
            &mut self.parameter_editor,
            &mut self.selection_filter,
            &mut self.history_browser,
        );
        super::frame_inputs::draw_document_panels(
            ui,
            request,
            area,
            self.home.active,
            (doc_files, prefs, doc_tabs),
            (ws, params, sel, hist),
            &mut selected,
        )?;
        let close_prompt = super::close_prompt_scale::scale_optional(
            self.document_files.close_prompt_semantics(),
            request.layout_scale(),
        );
        let cancelled_pick = self.ribbon.cancel_unrouted_model_pick(&selected);
        home_follows_actions(&mut self.home, &selected);
        self.document_tabs.tiles.take_arrangement(&mut selected);
        self.known_documents.clone_from(&request.commands.documents);
        self.known_document_type = request.commands.document_type;
        self.workspaces.note_created(&selected);
        let (popup_open, doubled) = sketch_activation(ui, request, &mut self.popup_was_open);
        if popup_open {
            self.document_tabs.previews.showing = None;
        }
        let look = crate::declarative::operation_dialogs::viewport_menu::ViewportMenuLook {
            icons: &self.icons.presentation,
            marking_menu_enabled: self.workspace.marking_menu_enabled,
        };
        self.declarative
            .operation_dialogs
            .draw(ui, request, &look, &mut selected);
        if request.commands.document_pictures_available {
            self.document_tabs.previews.enqueue_picture(&mut selected);
        }
        let panel = &mut self.declarative.property_panel;
        panel.set_document_corner([area.left, area.top]);
        let view = [area.left, area.top, area.right, area.bottom];
        self.declarative.viewport_legends.set_area(view);
        self.declarative.addin_panels.set_area(view);
        let declarative_events = self.declarative.draw_frame_surfaces(ui, declarative_ctx);
        crate::loading_modal::draw(ui, request);
        let dock_lifecycle_changed = self.dock_lifecycle.reconcile_native_tabs(ui)?;
        let snapshot = self.capture_controls(request.extent)?;
        let extra_layout = cancelled_pick || self.workspace_needs_frame(home_was_active);
        let flags = [popup_open, dock_lifecycle_changed, extra_layout];
        let over = (self.dimension_value_editor.over_label, false, false);
        let mut accessible_widgets =
            crate::accessibility::finish_frame_capture(accessible_capture, request.layout_scale());
        crate::sketch::constraint_glyphs::describe_glyphs(
            request,
            &sketch_marks,
            &mut accessible_widgets,
        );
        let (capture, activity) = self.finalize_frame_activity(request, flags, over)?;
        Ok(GuiFrameOutput {
            window_action,
            window_controls,
            close_prompt,
            accessible_widgets,
            accessibility_popup_active: self.popup_was_open,
            draws: snapshot,
            actions: selected,
            declarative_events,
            parameter_actions,
            sketch_marks,
            extrude_profile_target: None,
            capture,
            sketch_double_click: doubled,
            activity,
            document_area: area.framebuffer_region(request.layout_scale(), request.extent),
            window_tiles: self
                .document_tabs
                .tiles
                .output(request.layout_scale(), request.extent),
        })
    }
}
