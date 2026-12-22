// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Command Bar REPL, notice funnel, and single-source typing/chord routing (ADR-0037).
use crate::clock::Instant;
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART};
use oblikovati_gui::{
    GuiCommandBarAction, GuiCommandBarLine, GuiCommandBarState, GuiLineCommand, GuiPreciseMode,
    GuiPrecisePoint, GuiShellAction,
};
use oblikovati_model::{
    cmdline::{CommandSeverity, CommandSubmission, CommandToken, CommandVocabulary},
    keymap::{ChordMatchOutcome, KeymapContext},
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

use crate::DesktopCommandNotice;

impl_desktop_owner! {
    /// Snapshot the current Command Bar state for GUI rendering.
    pub(super) fn gui_command_bar_state(&self) -> GuiCommandBarState {
        let prompt = self.active_command_bar_prompt();
        let options = self.active_command_bar_options();
        GuiCommandBarState {
            lines: self
                .command_window
                .scrollback()
                .lines()
                .iter()
                .map(GuiCommandBarLine::from)
                .collect(),
            history: self.command_window.scrollback().history().to_vec(),
            prompt,
            options,
            active_chord_prefix: self.command_window.chord_prefix().to_owned(),
            focus_request_seq: self.command_window.focus_request_seq(),
            type_seed: self
                .command_window
                .type_seed()
                .map(|(seq, text)| (seq, text.to_owned())),
            toggle_request_seq: self.command_window.toggle_request_seq(),
            pending_action: self
                .pending_command_action
                .as_ref()
                .map(|(seq, action)| (*seq, Box::new(action.clone()))),
        }
    }

    /// Derive the active `KeymapContext` from the open document and active sketch state.
    pub(super) fn active_keymap_context(&self) -> KeymapContext {
        if self.active_sketch_edit().is_some() {
            return KeymapContext::Sketch2D;
        }
        let Some(doc) = self.files.workspace().active_document() else {
            return KeymapContext::Global;
        };
        if self.active_spatial_sketch_for(doc).is_some() {
            return KeymapContext::Sketch3D;
        }
        let Ok(doc_type) = self.files.document_type(doc) else {
            return KeymapContext::Global;
        };
        match doc_type {
            DOCUMENT_PART => KeymapContext::Part,
            DOCUMENT_ASSEMBLY => KeymapContext::Assembly,
            DOCUMENT_DRAWING => KeymapContext::Drawing,
            _ => KeymapContext::Global,
        }
    }

    /// Queue a GUI-owned dialog action so `GuiFrameEngine` opens it on the next frame.
    pub(super) fn queue_pending_command_action(&mut self, action: GuiShellAction) {
        self.pending_command_action_seq = self.pending_command_action_seq.saturating_add(1);
        self.pending_command_action = Some((self.pending_command_action_seq, action));
    }

    /// Funnel a `DesktopCommandNotice` into the Command Bar scrollback with matching severity.
    pub(super) fn record_notice_in_command_bar(&mut self, notice: &DesktopCommandNotice) {
        let severity = match notice {
            DesktopCommandNotice::Ready => return,
            DesktopCommandNotice::PlacementPrompt { .. } => CommandSeverity::Prompt,
            DesktopCommandNotice::NoActiveDocument
            | DesktopCommandNotice::SavePathRequired { .. }
            | DesktopCommandNotice::SaveRequiresExitEnvironment { .. }
            | DesktopCommandNotice::SavedWithWarning { .. }
            | DesktopCommandNotice::ClosedWithWarning { .. } => CommandSeverity::Warning,
            DesktopCommandNotice::ThemeFilesDeclined { .. }
            | DesktopCommandNotice::WindowCaptureFailed { .. }
            | DesktopCommandNotice::DrawingWindowFailed { .. }
            | DesktopCommandNotice::AuthoringFailed { .. }
            | DesktopCommandNotice::SketchEditFailed { .. }
            | DesktopCommandNotice::PreviewFailed { .. }
            | DesktopCommandNotice::SelectionFailed { .. }
            | DesktopCommandNotice::SelectionCueFailed { .. }
            | DesktopCommandNotice::HoverFailed { .. }
            | DesktopCommandNotice::PlacementFailed { .. }
            | DesktopCommandNotice::AddInStartupFailed { .. }
            | DesktopCommandNotice::HistoryFailed { .. }
            | DesktopCommandNotice::SaveFailed { .. }
            | DesktopCommandNotice::CloseFailed { .. } => CommandSeverity::Error,
            _ => CommandSeverity::Info,
        };
        self.command_window
            .scrollback_mut()
            .append(notice.message(), severity);
    }

    /// Resolve shortcuts in the active authoring context and echo canonical command words.
    pub(super) fn resolve_desktop_shortcut(&mut self, event: ViewportEvent) -> ViewportEvent {
        let ctx = self.active_keymap_context();
        let resolved = self
            .shortcut_keys
            .resolve_in_context(&self.keymap, ctx, event);
        if let Some(action_id) = self.shortcut_keys.take_last_action_id() {
            self.chord_matcher.reset();
            self.command_window.set_chord_prefix("");
            match action_id.as_str() {
                "View.CommandWindow" => self.command_window.request_toggle(),
                "Help.CommandManual" => {
                    for line in CommandVocabulary::default_vocabulary().help_lines(None) {
                        self.command_window.append_info(line);
                    }
                }
                "tool.cancel" => {
                    if self.create_features.assembly_free_move.active {
                        self.end_assembly_free_move();
                    } else if self.create_features.spatial_sketch.active.is_none() {
                        self.command_window.request_focus();
                    }
                }
                other => {
                    let word = self.keymap.canonical_word(other);
                    self.command_window.append_echo(&word);
                    self.command_window.scrollback_mut().record_command(&word);
                }
            }
        }
        resolved
    }

    /// Single-source typing funnel for unhandled viewport events:
    /// 1) Existing sketch-alias routing when in sketch Ready/Copy/Offset.
    /// 2) Multi-key chord sequence matching (`CO`, `TR`, `EX`, `MI`, etc.).
    /// 3) Bare printable key handoff to the Command Bar (outside placement HUDs).
    pub(super) fn funnel_viewport_typing(
        &mut self,
        event: ViewportEvent,
    ) -> (bool, Option<GuiShellAction>) {
        if let (true, action) = self.route_sketch_alias(event) {
            return (true, action);
        }
        if matches!(
            event,
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false)
        ) {
            self.chord_matcher.reset();
            self.command_window.set_chord_prefix("");
            return (false, None);
        }
        if let ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Escape,
            pressed: true,
            ..
        }) = event
        {
            if !self.chord_matcher.prefix().is_empty() {
                self.chord_matcher.reset();
                self.command_window.set_chord_prefix("");
                self.command_window.request_focus();
                return (true, None);
            }
            return (false, None);
        }
        let ViewportEvent::Input(ViewportInput::Text(ch)) = event else {
            return (false, None);
        };
        if !ch.is_ascii_alphanumeric() {
            return (false, None);
        }
        // Do not steal keystrokes while a 2D or 3D sketch owns typing/shortcuts.
        if self.sketch_tool.is_some() || self.create_features.spatial_sketch.active.is_some() {
            return (false, None);
        }
        let ctx = self.active_keymap_context();
        match self.chord_matcher.push_key(ch, ctx, Instant::now()) {
            ChordMatchOutcome::Prefix(prefix) => {
                self.command_window.set_chord_prefix(&prefix);
                return (true, None);
            }
            ChordMatchOutcome::Matched {
                sequence,
                action_id,
            } => {
                self.command_window.set_chord_prefix("");
                self.command_window.append_echo(&sequence);
                self.command_window
                    .scrollback_mut()
                    .record_command(&sequence);
                if let Some(action) = GuiShellAction::from_command_id(&action_id) {
                    if is_gui_dialog_action(&action) {
                        self.queue_pending_command_action(action);
                        return (true, None);
                    }
                    return (true, Some(action));
                }
            }
            ChordMatchOutcome::NoMatch => {
                self.command_window.set_chord_prefix("");
            }
        }
        let mut seed = String::new();
        seed.push(ch.to_ascii_lowercase());
        self.command_window.begin_typing(&seed);
        (true, None)
    }

    /// Execute one Command Bar widget action from the GUI.
    pub(super) fn apply_command_bar_action(
        &mut self,
        action: &GuiCommandBarAction,
    ) -> Result<Option<GuiShellAction>, String> {
        match action {
            GuiCommandBarAction::Clear => {
                self.command_window.scrollback_mut().clear();
                Ok(None)
            }
            GuiCommandBarAction::Toggle => {
                self.command_window.request_toggle();
                Ok(None)
            }
            GuiCommandBarAction::Cancel => {
                self.chord_matcher.reset();
                self.command_window.set_chord_prefix("");
                self.command_window.reset_interaction();
                if self.sketch_tool.is_some() {
                    let _ = self.retire_sketch_tool();
                    self.command_window.append_info("Active tool cancelled.");
                }
                if self.create_features.spatial_sketch.active.is_none() {
                    self.command_window.request_focus();
                }
                Ok(None)
            }
            GuiCommandBarAction::SelectOption(opt) => self.submit_command_line_input(opt),
            GuiCommandBarAction::Submit(line) => self.submit_command_line_input(line),
        }
    }

    /// Submit one command line through the ADR-0037 REPL.
    pub(super) fn submit_command_line_input(
        &mut self,
        line: &str,
    ) -> Result<Option<GuiShellAction>, String> {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("STATUS") {
            self.command_window.append_echo(trimmed);
            let ctx = self.active_keymap_context().label();
            let doc = self
                .files
                .workspace()
                .active_document()
                .map_or_else(|| "none".to_owned(), |id| id.to_string());
            self.command_window
                .append_info(format!("Document: {doc} | Context: {ctx}"));
            return Ok(None);
        }
        let tool_active = self.sketch_tool.is_some();
        let options_owned = self.active_command_bar_options();
        let options_ref: Vec<&str> = options_owned.iter().map(String::as_str).collect();
        match self
            .command_window
            .classify_submission(trimmed, tool_active, &options_ref)
        {
            CommandSubmission::Empty | CommandSubmission::HandledLocally => Ok(None),
            CommandSubmission::FinishActiveTool => {
                self.finish_active_command_tool()?;
                Ok(None)
            }
            CommandSubmission::ActiveToolToken(token) => {
                self.apply_active_tool_token(token)?;
                Ok(None)
            }
            CommandSubmission::UnrecognizedToken(raw) => {
                self.command_window
                    .append_error(format!("Unrecognized input: {raw:?}"));
                Ok(None)
            }
            CommandSubmission::StartCommand { word, inline } => {
                self.dispatch_command_word(&word, &inline)
            }
        }
    }

    fn dispatch_command_word(
        &mut self,
        word: &str,
        inline: &[String],
    ) -> Result<Option<GuiShellAction>, String> {
        let Some(action_id) = self.keymap.resolve_command_word(word).map(str::to_owned) else {
            self.command_window
                .append_error(format!("Unknown command: {word:?}"));
            return Ok(None);
        };
        if action_id == "tool.cancel" {
            return self.apply_command_bar_action(&GuiCommandBarAction::Cancel);
        }
        if action_id == "View.CommandWindow" {
            self.command_window.request_toggle();
            return Ok(None);
        }
        if action_id == "Help.CommandManual" {
            let query = inline.first().map(String::as_str);
            for line in CommandVocabulary::default_vocabulary().help_lines(query) {
                self.command_window.append_info(line);
            }
            return Ok(None);
        }
        if action_id == "View.Close" {
            if let Some(doc) = self.files.workspace().active_document() {
                return Ok(Some(GuiShellAction::CloseDocument(
                    oblikovati_api::wire::CloseDocumentArgs {
                        id: doc,
                        force: false,
                    },
                )));
            }
            self.command_window.append_warning("No active document to close.");
            return Ok(None);
        }
        let Some(action) = GuiShellAction::from_command_id(&action_id) else {
            self.command_window.append_info(format!(
                "{word} ({action_id}): recognized command; interactive workflow not yet ported."
            ));
            return Ok(None);
        };
        if !inline.is_empty()
            && let GuiShellAction::PlaceSketchTool(tool) = action
        {
            self.command_window.reset_interaction();
            <Self as crate::HeadSketchWork>::place_sketch_tool_from_gui(self, tool)?;
            for raw in inline {
                let opts_owned = self.active_command_bar_options();
                let opts_ref: Vec<&str> = opts_owned.iter().map(String::as_str).collect();
                let Some(token) = self.command_window.parse_step_token(raw, &opts_ref) else {
                    self.command_window
                        .append_error(format!("Unrecognized argument: {raw:?}"));
                    return Ok(None);
                };
                self.apply_active_tool_token(token)?;
            }
            return Ok(None);
        }
        if is_gui_dialog_action(&action) {
            self.queue_pending_command_action(action);
            return Ok(None);
        }
        Ok(Some(action))
    }

    fn apply_active_tool_token(&mut self, token: CommandToken) -> Result<(), String> {
        match token {
            CommandToken::Coord(coord) => {
                let point = GuiPrecisePoint {
                    first: format!("{}", coord.x),
                    second: format!("{}", coord.y),
                    mode: GuiPreciseMode::XAndY,
                    relative: false,
                };
                self.precise_point_from_gui(&point)?;
                Ok(())
            }
            CommandToken::Keyword(kw) => {
                if kw.eq_ignore_ascii_case("Close") {
                    self.line_command_from_gui(GuiLineCommand::Close)?;
                } else if kw.eq_ignore_ascii_case("Done") {
                    self.finish_active_command_tool()?;
                } else if kw.eq_ignore_ascii_case("Cancel") {
                    let _ = self.retire_sketch_tool();
                    self.command_window.reset_interaction();
                }
                Ok(())
            }
            CommandToken::Value(v) => {
                self.command_window.append_info(format!("Value {v} noted."));
                Ok(())
            }
        }
    }

    fn finish_active_command_tool(&mut self) -> Result<(), String> {
        self.command_window.reset_interaction();
        if self.sketch_tool.is_some() {
            let _ = self.retire_sketch_tool();
            self.command_window.append_info("Command finished.");
        }
        Ok(())
    }

    fn active_command_bar_prompt(&self) -> String {
        if let Some(DesktopCommandNotice::PlacementPrompt { message }) = &self.command_notice {
            return message.clone();
        }
        self.command_window.active_prompt().to_owned()
    }

    fn active_command_bar_options(&self) -> Vec<String> {
        if let Some(menu) = self.gui_line_command_menu() {
            let mut opts = Vec::new();
            if menu.close_enabled {
                opts.push("Close".to_owned());
            }
            opts.push("Done".to_owned());
            opts.push("Cancel".to_owned());
            return opts;
        }
        if self.sketch_tool.is_some() {
            return vec!["Done".to_owned(), "Cancel".to_owned()];
        }
        self.command_window.active_options().to_vec()
    }
}

/// Actions whose interactive Properties dialog is owned by `GuiFrameEngine`.
pub(crate) fn is_gui_dialog_action(action: &GuiShellAction) -> bool {
    matches!(
        action,
        GuiShellAction::ChooseSketchPlane
            | GuiShellAction::ChooseSketchPlaneForExtrude
            | GuiShellAction::OpenExtrude
            | GuiShellAction::OpenFillet
            | GuiShellAction::OpenChamfer
            | GuiShellAction::OpenShellFeature
            | GuiShellAction::OpenMoveBody
            | GuiShellAction::OpenOffsetPlane
            | GuiShellAction::OpenSelectionFilter
            | GuiShellAction::OpenHistoryBrowser
            | GuiShellAction::OpenAssemblyBom
            | GuiShellAction::Revolve(oblikovati_gui::GuiRevolveAction::Open)
            | GuiShellAction::Sweep(oblikovati_gui::GuiSweepAction::Open)
            | GuiShellAction::Loft(oblikovati_gui::GuiLoftAction::Open)
            | GuiShellAction::Coil(oblikovati_gui::GuiCoilAction::Open)
            | GuiShellAction::Rib(oblikovati_gui::GuiRibAction::Open)
            | GuiShellAction::Emboss(oblikovati_gui::GuiEmbossAction::Open)
            | GuiShellAction::Decal(oblikovati_gui::GuiDecalAction::Open)
            | GuiShellAction::Hole(oblikovati_gui::GuiHoleAction::Open)
            | GuiShellAction::Combine(oblikovati_gui::GuiCombineAction::Open)
            | GuiShellAction::Draft(oblikovati_gui::GuiDraftAction::Open)
            | GuiShellAction::Thread(oblikovati_gui::GuiThreadAction::Open)
            | GuiShellAction::DeleteFace(oblikovati_gui::GuiDeleteFaceAction::Open)
            | GuiShellAction::ReplaceFace(oblikovati_gui::GuiReplaceFaceAction::Open)
            | GuiShellAction::ThickenOffset(oblikovati_gui::GuiThickenOffsetAction::Open)
            | GuiShellAction::Stitch(oblikovati_gui::GuiStitchAction::Open)
            | GuiShellAction::DirectEdit(oblikovati_gui::GuiDirectEditAction::Open)
            | GuiShellAction::Split(oblikovati_gui::GuiSplitAction::Open)
            | GuiShellAction::SurfaceTrim(oblikovati_gui::GuiSurfaceTrimAction::Open)
            | GuiShellAction::Sculpt(oblikovati_gui::GuiSculptAction::Open)
            | GuiShellAction::RuledSurface(oblikovati_gui::GuiRuledSurfaceAction::Open)
            | GuiShellAction::ExtendSurface(oblikovati_gui::GuiExtendSurfaceAction::Open)
            | GuiShellAction::BoundaryPatch(oblikovati_gui::GuiBoundaryPatchAction::Open)
            | GuiShellAction::CircularPattern(oblikovati_gui::GuiCircularPatternAction::Open)
            | GuiShellAction::Mirror(oblikovati_gui::GuiMirrorAction::Open)
            | GuiShellAction::RectangularPattern(oblikovati_gui::GuiRectangularPatternAction::Open)
            | GuiShellAction::SketchDrivenPattern(
                oblikovati_gui::GuiSketchDrivenPatternAction::Open
            )
            | GuiShellAction::Derive(oblikovati_gui::GuiDeriveAction::Open)
            | GuiShellAction::WorkPlane(oblikovati_gui::GuiWorkPlaneAction::Start(_))
            | GuiShellAction::FreeformBox(oblikovati_gui::GuiFreeformBoxAction::Open)
            | GuiShellAction::FreeformPlane(oblikovati_gui::GuiFreeformPlaneAction::Open)
            | GuiShellAction::FreeformQuadball(oblikovati_gui::GuiFreeformQuadballAction::Open)
            | GuiShellAction::AssemblyConstraint(
                oblikovati_gui::GuiAssemblyConstraintAction::OpenPlace
            )
            | GuiShellAction::AssemblyMirror(oblikovati_gui::GuiAssemblyMirrorAction::Open)
            | GuiShellAction::AssemblyPattern(oblikovati_gui::GuiAssemblyPatternAction::Open)
            | GuiShellAction::CopyComponents(oblikovati_gui::GuiCopyComponentsAction::Open)
    ) || matches!(
        action,
        GuiShellAction::AssemblyJoint(inner)
            if matches!(**inner, oblikovati_gui::GuiAssemblyJointAction::OpenPlace)
    )
}
