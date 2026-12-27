// SPDX-License-Identifier: GPL-2.0-only
//! Pattern Component and Edit Component Pattern (#4433). The window keeps the texts, and this
//! module keeps the selected component, axes, edges, and point.

mod arrows;
mod layout;

use super::{DesktopRuntime, assembly_panels_helpers::component_number};
use arrows::direction_arrows;
use layout::Solved;
use oblikovati_api::wire::*;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiCommandState, GuiPatternAction, GuiPatternChoice, GuiPatternDraft, GuiPatternMode,
    GuiPatternPick, GuiPatternWindow, GuiRelationshipSide,
};
use oblikovati_workspace::DocumentFiles;

const ARROW: [f32; 4] = [1.0, 0.75, 0.1, 1.0];

/// The open window. The directions are the columns, the rows, and the turn axis.
#[derive(Clone, Debug)]
pub(super) struct PatternWindow {
    assembly: DocumentId,
    editing: Option<u64>,
    draft: GuiPatternDraft,
    /// The components that the pattern repeats; the layout is the one of the first component.
    seeds: Vec<OccurrenceInfo>,
    /// The component and the number of the pattern feature that this pattern follows, and its name.
    followed: Option<((u64, u64), String)>,
    /// The components come from the selection before the command, thus the next one replaces them.
    is_preselected: bool,
    directions: [Option<GuiRelationshipSide>; 3],
    radius_point: Option<GuiRelationshipSide>,
    /// The layout and the places of its copies, or why there are none yet.
    solved: Solved,
}

impl PatternWindow {
    fn new(assembly: DocumentId, mode: GuiPatternMode) -> Self {
        Self {
            assembly,
            editing: None,
            draft: GuiPatternDraft {
                mode,
                ..GuiPatternDraft::default()
            },
            seeds: Vec::new(),
            followed: None,
            is_preselected: false,
            directions: [None, None, None],
            radius_point: None,
            solved: Err(String::new()),
        }
    }

    fn shown(&self) -> GuiPatternWindow {
        let label = |side: &Option<GuiRelationshipSide>| {
            let label = side.as_ref().map(|side| side.label.clone());
            label.unwrap_or_default()
        };
        let seeds: Vec<_> = self.seeds.iter().map(|seed| seed.name.as_str()).collect();
        GuiPatternWindow {
            is_edit: self.editing.is_some(),
            draft: self.draft.clone(),
            component: seeds.join(", "),
            followed: self
                .followed
                .as_ref()
                .map_or_else(String::new, |(_, name)| name.clone()),
            directions: self.directions.each_ref().map(label),
            radius_point: label(&self.radius_point),
            can_accept: self.solved.is_ok(),
            refusal: self.solved.as_ref().err().cloned().unwrap_or_default(),
        }
    }

    fn seed_ids(&self) -> Vec<u64> {
        self.seeds.iter().map(|seed| seed.id).collect()
    }

    /// Add a component, or remove one that the user selects again.
    fn choose_seed(&mut self, seed: OccurrenceInfo) {
        if std::mem::take(&mut self.is_preselected) {
            self.seeds.clear();
        }
        let known = self.seeds.iter().position(|own| own.id == seed.id);
        match known {
            Some(index) => drop(self.seeds.remove(index)),
            None => self.seeds.push(seed),
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The commands that open Pattern Component, two of them with a mode.
    pub(super) fn try_pattern_command(&mut self, command: &str) -> Result<bool, String> {
        let mode = match command {
            "Assembly.Pattern" => GuiPatternMode::Associative,
            "Assembly.RectangularPattern" => GuiPatternMode::Rectangular,
            "Assembly.CircularPattern" => GuiPatternMode::Circular,
            _ => return Ok(false),
        };
        let front = self.workspace.active_document();
        let front = front.filter(|it| it.as_assembly().is_some());
        let assembly = front.map(|it| it.id());
        let assembly =
            assembly.ok_or_else(|| format!("{command}: expected an open assembly in front"))?;
        let selected = self.selected_model_items().to_vec();
        self.show_pattern_window(PatternWindow::new(assembly, mode));
        let components = selected.iter();
        for item in components.filter(|item| component_number(item).is_ok()) {
            self.offer_pattern_item(item)?;
        }
        if let Some(window) = &mut self.frame.pattern {
            window.is_preselected = true;
        }
        Ok(true)
    }

    fn show_pattern_window(&mut self, window: PatternWindow) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.clear_model_items();
        self.frame.pattern = Some(window);
        self.solve_pattern();
    }

    fn edit_component_pattern(&mut self, id: u64) -> Result<(), String> {
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or("Edit Component Pattern: expected an open assembly")?;
        let records = self.workspace.pattern_records();
        let record = records.into_iter().find(|record| record.id == id);
        let record = record.ok_or_else(|| format!("pattern {id}: expected a pattern"))?;
        let layout = record.layout.ok_or_else(|| {
            let name = &record.name;
            format!("{name}: expected a pattern with axes, got one that the API made from numbers")
        })?;
        let mut window = PatternWindow::new(assembly, GuiPatternMode::Rectangular);
        window.editing = Some(id);
        window.draft.active = None;
        for seed in record
            .elements
            .first()
            .iter()
            .flat_map(|it| &it.occurrences)
        {
            window.seeds.push(self.placed_component(*seed)?);
        }
        self.read_layout(&mut window, &layout)?;
        self.show_pattern_window(window);
        Ok(())
    }

    pub(super) fn pattern_action(&mut self, action: &GuiPatternAction) {
        let done = match action {
            GuiPatternAction::Change(draft) => {
                self.change_pattern_draft(draft);
                Ok(())
            }
            GuiPatternAction::Accept => self.accept_pattern(),
            GuiPatternAction::Close => {
                let _ = self.close_pattern_window();
                Ok(())
            }
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    fn change_pattern_draft(&mut self, draft: &GuiPatternDraft) {
        let Some(window) = &mut self.frame.pattern else {
            return;
        };
        let was_active = window.draft.active;
        window.draft = draft.clone();
        if draft.active == Some(GuiPatternPick::RadiusPoint) && !draft.keeps_orientation {
            window.draft.active = None;
        }
        if window.draft.active != was_active {
            self.status_message = prompt(window.draft.active).into();
        }
        self.solve_pattern();
    }

    fn accept_pattern(&mut self) -> Result<(), String> {
        let window = self.frame.pattern.clone();
        let window = window.ok_or("Pattern Component: expected an open window")?;
        let (layout, _) = window.solved.clone()?;
        let (assembly, seeds) = (window.assembly, window.seed_ids());
        let done = match window.editing {
            Some(id) => self.workspace.edit_pattern(assembly, id, &layout),
            None => {
                let made = self.workspace.add_pattern(assembly, &seeds, &layout);
                made.map(drop)
            }
        };
        done.map_err(|cause| cause.to_string())?;
        let _ = self.close_pattern_window();
        self.sync_display_from_workspace().map(drop)
    }

    /// Escape and Cancel close the window and change nothing; false when no window is open.
    pub(super) fn close_pattern_window(&mut self) -> bool {
        let was_open = self.frame.pattern.take().is_some();
        if was_open {
            self.status_message = "Ready".into();
        }
        was_open
    }

    /// True while a selection button of the window waits for a click.
    pub(super) fn takes_pattern_items(&self) -> bool {
        let front = self.workspace.active_document_id();
        let window = self.frame.pattern.as_ref();
        window.is_some_and(|it| Some(it.assembly) == front && it.draft.active.is_some())
    }

    /// A click in the view gives its geometry to the active selection button.
    pub(super) fn pick_pattern_item(&mut self, position: [i32; 2]) {
        for kind in self.wanted_pattern_kinds() {
            let picked = match self.item_at(*kind, position) {
                Ok(None) => continue,
                Ok(Some(item)) => self.offer_pattern_item(&item),
                Err(reason) => Err(reason),
            };
            if let Err(reason) = picked {
                self.status_message = reason;
            }
            return;
        }
    }

    fn wanted_pattern_kinds(&self) -> &'static [SelectorKind] {
        let window = self.frame.pattern.as_ref();
        match window.and_then(|window| window.draft.active) {
            Some(GuiPatternPick::RadiusPoint) => &[SelectorKind::Vertex],
            Some(GuiPatternPick::PartPattern) => &[SelectorKind::Face],
            Some(GuiPatternPick::Column | GuiPatternPick::Row | GuiPatternPick::Axis) => {
                &[SelectorKind::Edge, SelectorKind::Face]
            }
            _ => &[SelectorKind::Body],
        }
    }

    /// Give a row or a picked item to the active button; the button is then complete.
    pub(super) fn offer_pattern_item(&mut self, item: &str) -> Result<(), String> {
        let window = self.frame.pattern.as_ref();
        let Some(pick) = window.and_then(|window| window.draft.active) else {
            return Ok(());
        };
        if pick == GuiPatternPick::PartPattern {
            return self.follow_part_pattern(item);
        }
        if pick == GuiPatternPick::Component {
            let seed = self.placed_component(component_number(item)?)?;
            return self.finish_pattern_pick(|window| window.choose_seed(seed));
        }
        let side = Some(self.relationship_side(item)?);
        self.finish_pattern_pick(|window| match pick {
            GuiPatternPick::Column => window.directions[0] = side,
            GuiPatternPick::Row => window.directions[1] = side,
            GuiPatternPick::Axis => window.directions[2] = side,
            _ => window.radius_point = side,
        })
    }

    fn follow_part_pattern(&mut self, item: &str) -> Result<(), String> {
        let side = self.relationship_side(item)?;
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or("Feature Pattern Select: expected an open assembly")?;
        let found = self
            .workspace
            .part_pattern_at(assembly, side.component, &side.entity);
        let (feature, name) = found.map_err(|cause| format!("Feature Pattern Select: {cause}"))?;
        let followed = Some(((side.component, feature), name));
        self.finish_pattern_pick(|window| window.followed = followed)
    }

    fn finish_pattern_pick(
        &mut self,
        store: impl FnOnce(&mut PatternWindow),
    ) -> Result<(), String> {
        if let Some(window) = &mut self.frame.pattern {
            store(window);
            // The next click on a component adds it.
            if window.draft.active != Some(GuiPatternPick::Component) {
                window.draft.active = None;
            }
        }
        self.status_message = "Ready".into();
        self.solve_pattern();
        Ok(())
    }

    pub(super) fn pattern_choice(
        &mut self,
        id: u64,
        choice: GuiPatternChoice,
    ) -> Result<(), String> {
        match choice {
            GuiPatternChoice::Edit => self.edit_component_pattern(id),
            GuiPatternChoice::Suppress(element, suppressed) => {
                let args = SetPatternElementSuppressedArgs {
                    pattern: id,
                    element: element as i64,
                    suppressed,
                };
                let method = METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS;
                let _ = self.call_assembly_wire(method, &args)?;
                self.sync_display_from_workspace().map(drop)
            }
            GuiPatternChoice::Independent(element, independent) => {
                let assembly = self.workspace.active_document_id();
                let assembly = assembly.ok_or("Independent: expected an open assembly")?;
                let element = (id, element);
                let done = self
                    .workspace
                    .free_pattern_element(assembly, element, independent);
                done.map_err(|cause| cause.to_string())?;
                self.sync_display_from_workspace().map(drop)
            }
        }
    }

    pub(super) fn apply_pattern_window(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let window = self.frame.pattern.as_ref();
        let Some(window) = window.filter(|window| Some(window.assembly) == front) else {
            return;
        };
        commands.pattern_window = Some(window.shown());
        if let (Some(seed), Ok((layout, places))) = (window.seeds.first(), &window.solved) {
            let lines = direction_arrows(&seed.transform, layout, places);
            self.draw_lines(commands, ARROW, &lines);
        }
    }
}

const fn prompt(active: Option<GuiPatternPick>) -> &'static str {
    match active {
        None => "Ready",
        Some(GuiPatternPick::Component) => "Select components",
        Some(GuiPatternPick::PartPattern) => "Select a face of a feature pattern of a part",
        Some(GuiPatternPick::Column | GuiPatternPick::Row) => "Select an edge or an axis",
        Some(GuiPatternPick::Axis) => "Select an axis, an edge, or a round face",
        Some(GuiPatternPick::RadiusPoint) => "Define Radius Point",
    }
}
