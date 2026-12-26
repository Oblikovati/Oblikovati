// SPDX-License-Identifier: GPL-2.0-only
//! One real engine frame loop with the panels of an add-in.

use crate::{
    DeclarativeGuiEvent, GuiAccessibleRole as Role, GuiAccessibleWidget, GuiCommandState,
    GuiFrameEngine, GuiFrameOutput, GuiFrameRequest, GuiInputEvent, GuiPointerButton,
};
use oblikovati_api::{
    types::PanelControlKind,
    wire::{DockableWindowSpec, PanelControlSpec},
};
use oblikovati_command_core::{AddInControlId, AddInPanelEvent, AddInPanelSpecs};

pub(super) struct PanelWindow {
    pub engine: GuiFrameEngine,
    pub commands: GuiCommandState,
    /// The actions of the shell in all steps.
    pub actions: Vec<crate::GuiShellAction>,
}

impl PanelWindow {
    pub(super) fn new(specs: AddInPanelSpecs) -> Self {
        let engine = GuiFrameEngine::new().unwrap();
        let mut window = Self {
            engine,
            commands: GuiCommandState::default(),
            actions: Vec::new(),
        };
        window.show(specs);
        window
    }

    /// A floating window with the ID "win" that has `controls`.
    pub(super) fn with_controls(controls: Vec<PanelControlSpec>) -> Self {
        Self::new(window_specs(controls))
    }

    pub(super) fn show(&mut self, specs: AddInPanelSpecs) {
        self.engine.set_addin_panels(specs).unwrap();
        for _ in 0..4 {
            self.frame(&[]);
        }
    }

    pub(super) fn frame(&mut self, events: &[GuiInputEvent]) -> GuiFrameOutput {
        let request = GuiFrameRequest {
            extent: [1280, 900],
            status: None,
            events: events.to_vec(),
            delta_seconds: 1. / 60.,
            framebuffer_scale: [1.; 2],
            commands: self.commands.clone(),
        };
        self.engine.frame(&request).unwrap()
    }

    /// The number of corners of all drawn shapes: a new shape adds to it.
    pub(super) fn corners(&mut self) -> usize {
        let batches = self.frame(&[]).draws.batches;
        batches.iter().map(|batch| batch.vertices.len()).sum()
    }

    pub(super) fn widgets(&mut self) -> Vec<GuiAccessibleWidget> {
        self.frame(&[]).accessible_widgets
    }

    pub(super) fn widget(&mut self, label: &str) -> GuiAccessibleWidget {
        let widgets = self.widgets();
        let found = widgets.iter().rev().find(|one| one.label == label);
        found
            .unwrap_or_else(|| panic!("{label:?} is not in {widgets:#?}"))
            .clone()
    }

    pub(super) fn has(&mut self, label: &str) -> bool {
        self.widgets().iter().any(|one| one.label == label)
    }

    /// Click the middle of the widget and return the events of the panel.
    pub(super) fn click(&mut self, label: &str) -> Vec<DeclarativeGuiEvent> {
        let [left, top, right, bottom] = self.widget(label).bounds;
        self.click_at([(left + right) / 2., (top + bottom) / 2.])
    }

    /// True when the window with this title draws its content, thus its tab is in front.
    pub(super) fn has_dialog(&mut self, title: &str) -> bool {
        let widgets = self.widgets();
        let mut dialogs = widgets.iter().filter(|one| one.role == Role::Dialog);
        dialogs.any(|one| one.label == title)
    }

    pub(super) fn right_click(&mut self, label: &str) -> Vec<DeclarativeGuiEvent> {
        let [left, top, right, bottom] = self.widget(label).bounds;
        let middle = [(left + right) / 2., (top + bottom) / 2.];
        self.press_at(middle, GuiPointerButton::Right)
    }

    pub(super) fn click_at(&mut self, position: [f32; 2]) -> Vec<DeclarativeGuiEvent> {
        self.press_at(position, GuiPointerButton::Left)
    }

    fn press_at(
        &mut self,
        position: [f32; 2],
        button: GuiPointerButton,
    ) -> Vec<DeclarativeGuiEvent> {
        let press = |pressed| GuiInputEvent::PointerButton { button, pressed };
        let steps = [
            vec![GuiInputEvent::PointerMoved(position)],
            vec![press(true)],
            vec![press(false)],
            Vec::new(),
        ];
        self.play(&steps)
    }

    pub(super) fn type_text(&mut self, text: &str) -> Vec<DeclarativeGuiEvent> {
        self.play(&[vec![GuiInputEvent::Text(text.into())], Vec::new()])
    }

    fn play(&mut self, steps: &[Vec<GuiInputEvent>]) -> Vec<DeclarativeGuiEvent> {
        let frames: Vec<_> = steps.iter().map(|events| self.frame(events)).collect();
        let mut events = Vec::new();
        for frame in frames {
            self.actions.extend(frame.actions);
            events.extend(frame.declarative_events);
        }
        events
    }
}

pub(super) fn window_specs(controls: Vec<PanelControlSpec>) -> AddInPanelSpecs {
    AddInPanelSpecs {
        windows: vec![DockableWindowSpec {
            id: "win".into(),
            title: "Acme".into(),
            visible: true,
            controls: Some(controls),
            ..Default::default()
        }],
        ..Default::default()
    }
}

pub(super) fn control(kind: PanelControlKind, id: &str, text: &str) -> PanelControlSpec {
    PanelControlSpec {
        id: id.into(),
        kind,
        text: text.into(),
        ..Default::default()
    }
}

pub(super) fn value_of(control: &str, value: &str) -> DeclarativeGuiEvent {
    DeclarativeGuiEvent::AddInPanel(AddInPanelEvent::ValueChanged {
        at: AddInControlId {
            panel: "win".into(),
            control: control.into(),
        },
        value: value.into(),
    })
}
