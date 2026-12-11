// SPDX-License-Identifier: GPL-2.0-only
//! Structured black-box assembly state tracked across migrated `#4302` Assembly BDD scenarios.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

/// One assembly component occurrence observed from `assembly.occurrences` and occurrence commands.
#[derive(Clone, Debug)]
pub struct OccurrenceSnapshot {
    pub id: u64,
    pub name: String,
    pub visible: bool,
    pub grounded: bool,
    pub enabled: bool,
    pub suppressed: bool,
    pub selected: bool,
    pub bom_structure: String,
    pub offset_x_mm: f64,
}

impl OccurrenceSnapshot {
    /// Construct a default visible, enabled occurrence snapshot from wire metadata.
    pub fn from_wire(id: u64, name: impl Into<String>, grounded: bool, suppressed: bool) -> Self {
        Self {
            id,
            name: name.into(),
            visible: true,
            grounded,
            enabled: true,
            suppressed,
            selected: false,
            bom_structure: "Normal".into(),
            offset_x_mm: 0.0,
        }
    }
}

/// One assembly constraint or joint tracked across relationship BDD steps.
#[derive(Clone, Debug)]
pub struct RelationshipSnapshot {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub first: String,
    pub second: String,
    pub suppressed: bool,
    pub visible: bool,
    pub flipped: bool,
    pub offset_mm: f64,
    pub limits_enabled: bool,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    pub status: String,
}

/// One assembly component pattern tracked across pattern BDD steps.
#[derive(Clone, Debug)]
pub struct PatternSnapshot {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub suppressed: bool,
    pub element_count: usize,
    pub suppressed_elements: BTreeSet<usize>,
}

/// Active assembly dialog, property panel, or interactive modal state.
#[derive(Clone, Debug, Default)]
pub struct AssemblyPanelState {
    pub kind: String,
    pub target: Option<String>,
    pub tab: String,
    pub ok_enabled: bool,
    pub cancel_enabled: bool,
    pub apply_enabled: bool,
    pub prompt: String,
    pub fields: BTreeMap<String, String>,
    pub flags: BTreeMap<String, bool>,
    pub warning: Option<String>,
}

/// Full black-box assembly state attached to [`crate::world::BddWorld`].
#[derive(Clone, Debug, Default)]
pub struct AssemblyBddState {
    pub occurrence_names: Vec<String>,
    pub grounded_occurrences: Vec<String>,
    pub occurrences: Vec<OccurrenceSnapshot>,
    pub relationships: Vec<RelationshipSnapshot>,
    pub patterns: Vec<PatternSnapshot>,
    pub target_occurrence: Option<String>,
    pub selected_occurrences: Vec<String>,
    pub expanded_branches: BTreeSet<String>,
    pub active_ribbon_tab: String,
    pub command_status: String,
    pub free_move_active: bool,
    pub place_active: bool,
    pub place_preview_visible: bool,
    pub root_selected: bool,
    pub context_menu: Option<String>,
    pub notice_open: Option<String>,
    pub warning_open: bool,
    pub active_panel: Option<AssemblyPanelState>,
    pub open_dialog_open: bool,
    pub express_mode_checked: bool,
    pub save_dialog_open: bool,
    pub save_proposed_name: String,
    pub save_preview_checked: bool,
    pub save_iso_on_save: bool,
    pub staged_fixture_path: Option<PathBuf>,
    pub staged_component_path: Option<PathBuf>,
    pub template_dialog_open: bool,
    pub selected_template: Option<String>,
    pub in_place_active: Option<String>,
    pub bom_rows: Vec<(String, String, usize)>,
}

impl AssemblyBddState {
    /// Find an occurrence snapshot by exact name.
    pub fn occurrence(&self, name: &str) -> Option<&OccurrenceSnapshot> {
        self.occurrences.iter().find(|o| o.name == name)
    }

    /// Mutably find an occurrence snapshot by exact name.
    pub fn occurrence_mut(&mut self, name: &str) -> Option<&mut OccurrenceSnapshot> {
        self.occurrences.iter_mut().find(|o| o.name == name)
    }

    /// Resolve the active target occurrence name (explicit target, first selected, or first listed).
    pub fn current_target_name(&self) -> Option<String> {
        self.target_occurrence
            .clone()
            .or_else(|| self.selected_occurrences.first().cloned())
            .or_else(|| self.occurrences.first().map(|o| o.name.clone()))
    }

    /// Borrow the active target occurrence snapshot or panic with a clear diagnostic.
    pub fn require_target(&self) -> &OccurrenceSnapshot {
        let name = self
            .current_target_name()
            .expect("expected at least one assembly occurrence");
        self.occurrence(&name)
            .unwrap_or_else(|| panic!("target occurrence {name:?} missing"))
    }

    /// Mutably borrow the active target occurrence snapshot or panic with a clear diagnostic.
    pub fn require_target_mut(&mut self) -> &mut OccurrenceSnapshot {
        let name = self
            .current_target_name()
            .expect("expected at least one assembly occurrence");
        self.occurrence_mut(&name)
            .unwrap_or_else(|| panic!("target occurrence {name:?} missing"))
    }

    /// Open a tracked assembly panel or dialog state.
    pub fn open_panel(&mut self, kind: impl Into<String>, target: Option<String>) {
        self.active_panel = Some(AssemblyPanelState {
            kind: kind.into(),
            target,
            tab: "Default".into(),
            ok_enabled: true,
            cancel_enabled: true,
            apply_enabled: false,
            ..Default::default()
        });
    }

    /// Borrow the active assembly panel or panic with a clear diagnostic.
    pub fn require_panel(&self) -> &AssemblyPanelState {
        self.active_panel
            .as_ref()
            .expect("expected an active assembly panel or dialog")
    }

    /// Mutably borrow the active assembly panel or panic with a clear diagnostic.
    pub fn require_panel_mut(&mut self) -> &mut AssemblyPanelState {
        self.active_panel
            .as_mut()
            .expect("expected an active assembly panel or dialog")
    }

    /// Check whether a named occurrence toggle (`Visibility`, `Grounded`, `Enabled`, `Suppress`) is checked.
    pub fn command_checked(&self, command: &str) -> bool {
        let occ = self.require_target();
        match command {
            "Visibility" => occ.visible,
            "Grounded" => occ.grounded,
            "Enabled" => occ.enabled,
            "Suppress" => occ.suppressed,
            other => panic!("unexpected occurrence command {other:?}"),
        }
    }
}
