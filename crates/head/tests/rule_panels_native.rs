// SPDX-License-Identifier: GPL-2.0-only
//! Native desktop tests for Rule Automation execution and Rule Log isolation (#4185).
use oblikovati_api::client::Client;
use oblikovati_api::wire::CreateDocumentArgs;
use oblikovati_automation::dispatch::PollingDispatchWakeup;
use oblikovati_gui::{GuiRuleAction, GuiRuleLogStatus};
use oblikovati_head::{
    DesktopDispatchOptions, DesktopObservations, DesktopOwner, DesktopScripts, HeadOptions,
    HeadPresentation, HeadSketchWork, HeadWindow, HeadWork, HeadWorkStatus, NativeHeadWindow,
    ScriptDocumentOwner, run_window_with_owner,
};
use oblikovati_model::identity::SystemGuidSource;
use oblikovati_persistence::file_access::NativeDocumentFiles;
use oblikovati_script::{IsolatedLuaEngine, ScriptLimits};
use oblikovati_session::files::FileWorkspace;
use oblikovati_viewport::ViewportEvent;
use std::{cell::Cell, path::Path, rc::Rc, time::Duration};

type NativeScripts = DesktopScripts<
    DesktopOwner<
        DesktopObservations,
        DesktopObservations,
        NativeDocumentFiles,
        SystemGuidSource,
        DesktopObservations,
        PollingDispatchWakeup,
    >,
>;

struct RuleWindow {
    native: NativeHeadWindow,
    finished: Rc<Cell<bool>>,
}

impl HeadWindow for RuleWindow {
    fn submit_sketch_scene(
        &mut self,
        update: oblikovati_head::HeadSketchSceneUpdate,
    ) -> Result<(), String> {
        self.native.submit_sketch_scene(update)
    }
    fn submit_scene(&mut self, update: oblikovati_head::HeadSceneUpdate) -> Result<(), String> {
        self.native.submit_scene(update)
    }
    fn events(&mut self, limit: usize) -> Result<Vec<ViewportEvent>, String> {
        let mut events = self.native.events(limit)?;
        if self.finished.get() {
            events.push(ViewportEvent::CloseRequested);
        }
        Ok(events)
    }
    fn present(&mut self) -> Result<HeadPresentation, String> {
        self.native.present()
    }
    fn wait(&mut self, timeout: Option<Duration>) -> Result<bool, String> {
        if self.finished.get() {
            return Ok(false);
        }
        self.native.wait(timeout)
    }
    fn finish(&mut self) -> Result<(), String> {
        self.native.finish()
    }
}

struct RuleRunnerOwner {
    desktop: NativeScripts,
    finished: Rc<Cell<bool>>,
    expected_log_entries: usize,
}

impl HeadWork for RuleRunnerOwner {
    fn poll(&mut self, budget: usize) -> Result<HeadWorkStatus, String> {
        let activity = self.desktop.poll(budget)?;
        let log_len = self.desktop.gui_command_state()?.rules.log.len();
        if !self.desktop.console().is_active() && log_len >= self.expected_log_entries {
            self.finished.set(true);
        }
        Ok(activity)
    }
    fn close_allowed(&mut self) -> Result<bool, String> {
        // Native rule tests close as soon as the rule finishes without saving the scratch part.
        Ok(self.finished.get() && !self.desktop.console().is_active())
    }
    fn finish(&mut self) -> Result<(), String> {
        self.desktop.finish()
    }
}

impl HeadSketchWork for RuleRunnerOwner {}

fn desktop_with_part() -> (NativeScripts, u64) {
    let observations = DesktopObservations::default();
    let files = FileWorkspace::new(observations.clone(), NativeDocumentFiles);
    let owner = DesktopOwner::new(
        files,
        SystemGuidSource,
        observations,
        "alpha".into(),
        PollingDispatchWakeup,
        DesktopDispatchOptions::default(),
    )
    .with_themes(oblikovati_model::theme::ThemeLibrary::new(Vec::new(), "Dark").unwrap());
    let engine = IsolatedLuaEngine::new(
        Path::new(env!("CARGO_BIN_EXE_oblikovati")),
        vec![oblikovati_script::WORKER_ARGUMENT.into()],
    );
    let mut desktop = DesktopScripts::new(owner, engine, ScriptLimits::gui());
    let created = Client::new(desktop.document_owner_mut().script_host())
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "RuleTestPart".into(),
            ..Default::default()
        })
        .unwrap();
    (desktop, created.id)
}

fn run_until_log_count(desktop: NativeScripts, expected_log_entries: usize) -> NativeScripts {
    let finished = Rc::new(Cell::new(false));
    let mut owner = RuleRunnerOwner {
        desktop,
        finished: finished.clone(),
        expected_log_entries,
    };
    let mut window = RuleWindow {
        native: NativeHeadWindow::open().unwrap(),
        finished,
    };
    let summary = run_window_with_owner(&mut window, HeadOptions::default(), &mut owner).unwrap();
    assert!(summary.completed > 0);
    owner.desktop
}

#[test]
fn native_valid_rule_commits_parameter_edit_and_records_structured_rule_log() {
    let (mut desktop, document) = desktop_with_part();
    let source =
        "oblikovati.parameters.add{name='RuleWidth', expression='42 mm'}\nprint('RuleWidth=42 mm')";
    desktop
        .rule_action_from_gui(&GuiRuleAction::Create {
            document,
            name: "SetWidth".into(),
            source: source.into(),
        })
        .unwrap();
    let rule_id = desktop.gui_command_state().unwrap().rules.rules[0].id;
    desktop
        .rule_action_from_gui(&GuiRuleAction::Run {
            document,
            rule_id,
            name: "SetWidth".into(),
            source: source.into(),
        })
        .unwrap();

    let mut desktop = run_until_log_count(desktop, 1);
    let state = desktop.gui_command_state().unwrap();
    assert!(state.rules.running_rule_id.is_none());
    assert_eq!(state.rules.log.len(), 1);
    let entry = &state.rules.log[0];
    assert_eq!(entry.status, GuiRuleLogStatus::Succeeded);
    assert_eq!(entry.rule_name, "SetWidth");
    assert_eq!(entry.document, document);
    assert_eq!(entry.output, ["RuleWidth=42 mm"]);
    assert!(entry.error.is_none());
    assert!(!entry.timestamp.is_empty());
    assert!(
        state
            .parameters
            .iter()
            .any(|param| param.name == "RuleWidth" && param.expression == "42 mm"),
        "expected RuleWidth parameter committed by valid rule, got {:?}",
        state.parameters
    );
}

#[test]
fn native_failing_rule_logs_error_without_mutating_active_document() {
    let (mut desktop, document) = desktop_with_part();
    let before = desktop.gui_command_state().unwrap();
    let before_generation = before.document_generation;
    let before_parameters = before.parameters.clone();

    let bad_source = "error('invalid rule parameter')";
    desktop
        .rule_action_from_gui(&GuiRuleAction::Create {
            document,
            name: "BrokenRule".into(),
            source: bad_source.into(),
        })
        .unwrap();
    let rule_id = desktop.gui_command_state().unwrap().rules.rules[0].id;
    desktop
        .rule_action_from_gui(&GuiRuleAction::Run {
            document,
            rule_id,
            name: "BrokenRule".into(),
            source: bad_source.into(),
        })
        .unwrap();

    let mut desktop = run_until_log_count(desktop, 1);
    let after = desktop.gui_command_state().unwrap();
    assert_eq!(after.document_generation, before_generation);
    assert_eq!(after.parameters, before_parameters);
    assert_eq!(after.rules.log.len(), 1);
    let entry = &after.rules.log[0];
    assert_eq!(entry.status, GuiRuleLogStatus::Failed);
    assert_eq!(entry.rule_name, "BrokenRule");
    assert!(!entry.timestamp.is_empty());
    assert!(
        entry
            .error
            .as_deref()
            .is_some_and(|err| err.contains("invalid rule parameter")),
        "expected error message in Rule Log, got {:?}",
        entry.error
    );

    let invalid_api = "oblikovati.parameters.set{name='MissingParam', expression='10 mm'}";
    desktop
        .rule_action_from_gui(&GuiRuleAction::Run {
            document,
            rule_id,
            name: "BrokenRule".into(),
            source: invalid_api.into(),
        })
        .unwrap();
    let mut desktop = run_until_log_count(desktop, 2);
    let after_api_err = desktop.gui_command_state().unwrap();
    assert_eq!(after_api_err.document_generation, before_generation);
    assert_eq!(after_api_err.parameters, before_parameters);
    assert_eq!(after_api_err.rules.log.len(), 2);
    assert_eq!(after_api_err.rules.log[1].status, GuiRuleLogStatus::Failed);
    assert!(after_api_err.rules.log[1].error.is_some());
}
