// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Pattern Component / Edit Component Pattern dialog for the Assembly environment.
mod controls;
mod types;

pub(crate) use controls::{draw_viewport_overlay, forward_origin_pick};
use controls::{format_deg, format_mm, parse_count, parse_positive_deg, parse_positive_mm};
pub use types::{
    GuiAssemblyPatternAction, GuiAssemblyPatternArrow, GuiAssemblyPatternOriginPick,
    GuiAssemblyPatternPick, GuiAssemblyPatternPreview, GuiAssemblyPatternRequest,
    GuiBrowserComponentPattern, GuiBrowserComponentPatternElement,
};

use crate::declarative::view_models::assembly_dialogs::{
    DEFAULT_CIRCULAR_ANGLE_DEG, DEFAULT_CIRCULAR_COUNT, DEFAULT_RECTANGULAR_COUNT,
    DEFAULT_RECTANGULAR_SPACING_MM, GuiAssemblyCircularOrientation as AssemblyCircularOrientation,
    GuiAssemblyCircularPositioning as AssemblyCircularPositioning,
    GuiAssemblyPatternAxis as AssemblyPatternAxis, GuiAssemblyPatternMode as AssemblyPatternMode,
};
use crate::{
    GuiCommandState, GuiShellAction,
    application::document_creation::workspaces::WorkspaceArea,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use imgui::Ui;

pub(super) const CREATE_TITLE: &str = "Pattern Component";
pub(super) const EDIT_TITLE: &str = "Edit Component Pattern";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ActiveSelector {
    #[default]
    Component,
    FeaturePattern,
    ColumnDirection,
    RowDirection,
    CircularAxis,
    RadiusPoint,
}

pub(crate) struct AssemblyPatternDialog {
    dock: DockableState,
    open: bool,
    document: Option<u64>,
    edit_pattern_id: Option<u64>,
    pub(super) mode: AssemblyPatternMode,
    pub(super) active_selector: ActiveSelector,
    pub(super) seed_occurrence: String,
    pub(super) component: String,
    pub(super) column_axis: Option<AssemblyPatternAxis>,
    pub(super) column_count_text: String,
    pub(super) column_spacing_text: String,
    pub(super) column_reversed: bool,
    pub(super) row_axis: Option<AssemblyPatternAxis>,
    pub(super) row_count_text: String,
    pub(super) row_spacing_text: String,
    pub(super) row_reversed: bool,
    pub(super) circular_axis: Option<AssemblyPatternAxis>,
    pub(super) circular_count_text: String,
    pub(super) circular_angle_text: String,
    pub(super) circular_reversed: bool,
    pub(super) circular_positioning: AssemblyCircularPositioning,
    pub(super) circular_orientation: AssemblyCircularOrientation,
    pub(super) circular_radius_point: Option<String>,
    consumed_pick_seq: u64,
    consumed_origin_pick_seq: u64,
    last_published_preview: Option<GuiAssemblyPatternPreview>,
}

impl Default for AssemblyPatternDialog {
    fn default() -> Self {
        Self {
            dock: DockableState::default(),
            open: false,
            document: None,
            edit_pattern_id: None,
            mode: AssemblyPatternMode::Associative,
            active_selector: ActiveSelector::Component,
            seed_occurrence: String::new(),
            component: String::new(),
            column_axis: None,
            column_count_text: DEFAULT_RECTANGULAR_COUNT.to_string(),
            column_spacing_text: format_mm(DEFAULT_RECTANGULAR_SPACING_MM),
            column_reversed: false,
            row_axis: None,
            row_count_text: DEFAULT_RECTANGULAR_COUNT.to_string(),
            row_spacing_text: format_mm(DEFAULT_RECTANGULAR_SPACING_MM),
            row_reversed: false,
            circular_axis: None,
            circular_count_text: DEFAULT_CIRCULAR_COUNT.to_string(),
            circular_angle_text: format_deg(DEFAULT_CIRCULAR_ANGLE_DEG),
            circular_reversed: false,
            circular_positioning: AssemblyCircularPositioning::Incremental,
            circular_orientation: AssemblyCircularOrientation::Rotational,
            circular_radius_point: None,
            consumed_pick_seq: 0,
            consumed_origin_pick_seq: 0,
            last_published_preview: None,
        }
    }
}

impl DockableWindow for AssemblyPatternDialog {}

impl AssemblyPatternDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(CREATE_TITLE, &self.dock)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        if !self.open {
            return None;
        }
        if self.active_selector == ActiveSelector::RadiusPoint {
            return Some("Define Radius Point");
        }
        Some("Select components and pattern direction")
    }

    pub(crate) fn highlighted_origin_rows(&self) -> Vec<usize> {
        if !self.open {
            return Vec::new();
        }
        let mut rows = Vec::new();
        match self.mode {
            AssemblyPatternMode::Rectangular => {
                if let Some(axis) = self.column_axis {
                    rows.push(axis.origin_row_index());
                }
                if let Some(axis) = self.row_axis {
                    let row = axis.origin_row_index();
                    if !rows.contains(&row) {
                        rows.push(row);
                    }
                }
            }
            AssemblyPatternMode::Circular => {
                if let Some(axis) = self.circular_axis {
                    rows.push(axis.origin_row_index());
                }
            }
            AssemblyPatternMode::Associative => {}
        }
        rows
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        edit_pattern_id: Option<u64>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let consumed = state
            .assembly_pattern_pick
            .as_ref()
            .map_or(self.consumed_pick_seq, |pick| pick.seq);
        let consumed_origin = state
            .assembly_pattern_origin_pick
            .map_or(self.consumed_origin_pick_seq, |(seq, _)| seq);
        let mut next = Self {
            open: true,
            document: state.document,
            edit_pattern_id,
            consumed_pick_seq: consumed,
            consumed_origin_pick_seq: consumed_origin,
            ..Self::default()
        };
        if let Some(id) = edit_pattern_id
            && let Some(pattern) = state
                .browser
                .as_ref()
                .and_then(|b| b.component_patterns.iter().find(|p| p.id == id))
        {
            next.hydrate_from_pattern(pattern);
        }
        *self = next;
        actions.push(GuiShellAction::AssemblyPattern(match edit_pattern_id {
            Some(id) => GuiAssemblyPatternAction::OpenEdit(id),
            None => GuiAssemblyPatternAction::Open,
        }));
        self.publish_preview(actions);
    }

    fn hydrate_from_pattern(&mut self, pattern: &GuiBrowserComponentPattern) {
        self.mode = pattern.mode;
        self.seed_occurrence = pattern.seed_occurrence.clone();
        self.component = pattern.component.clone();
        self.column_axis = pattern.column_axis;
        self.column_count_text = pattern.column_count.to_string();
        self.column_spacing_text = format_mm(pattern.column_spacing_mm);
        self.column_reversed = pattern.column_reversed;
        self.row_axis = pattern.row_axis;
        self.row_count_text = if pattern.row_axis.is_some() {
            pattern.row_count.to_string()
        } else {
            "1".to_owned()
        };
        self.row_spacing_text = format_mm(pattern.row_spacing_mm);
        self.row_reversed = pattern.row_reversed;
        self.circular_axis = pattern.circular_axis;
        self.circular_count_text = pattern.circular_count.to_string();
        self.circular_angle_text = format_deg(pattern.circular_angle_deg);
        self.circular_reversed = pattern.circular_reversed;
        self.circular_positioning = pattern.circular_positioning;
        self.circular_orientation = pattern.circular_orientation;
        self.circular_radius_point = pattern.circular_radius_point.clone();
        self.active_selector = match pattern.mode {
            AssemblyPatternMode::Rectangular => ActiveSelector::ColumnDirection,
            AssemblyPatternMode::Circular => ActiveSelector::CircularAxis,
            AssemblyPatternMode::Associative => ActiveSelector::FeaturePattern,
        };
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.open {
            self.open = false;
            self.last_published_preview = None;
            actions.push(GuiShellAction::AssemblyPattern(
                GuiAssemblyPatternAction::Clear,
            ));
        }
    }

    pub(crate) fn handle_origin_pick(
        &mut self,
        pick: GuiAssemblyPatternOriginPick,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.open {
            return;
        }
        match (self.active_selector, pick) {
            (ActiveSelector::ColumnDirection, GuiAssemblyPatternOriginPick::Axis(axis)) => {
                self.column_axis = Some(axis);
            }
            (ActiveSelector::RowDirection, GuiAssemblyPatternOriginPick::Axis(axis)) => {
                self.row_axis = Some(axis);
            }
            (ActiveSelector::CircularAxis, GuiAssemblyPatternOriginPick::Axis(axis)) => {
                self.circular_axis = Some(axis);
            }
            (ActiveSelector::RadiusPoint, GuiAssemblyPatternOriginPick::CenterPoint) => {
                self.circular_radius_point = Some("Center Point".to_owned());
                self.active_selector = ActiveSelector::CircularAxis;
            }
            _ => return,
        }
        self.publish_preview(actions);
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.open {
            return;
        }
        if state.document != self.document {
            self.close(actions);
            return;
        }
        self.consume_browser_pick(state, actions);
        self.publish_preview(actions);
        let title = if self.edit_pattern_id.is_some() {
            EDIT_TITLE
        } else {
            CREATE_TITLE
        };
        let size = [320., 400.];
        let origin = [area.left + 24., area.top + 24.];
        Self::fit_dockable(ui, title, origin, size);
        let mut keep_open = self.open;
        let mut cancel_requested = false;
        let mut commit_requested = false;
        Self::dockable_window(ui, title, &mut keep_open).build(|| {
            crate::accessibility::record_dialog(ui, title);
            self.draw_contents(ui, &mut commit_requested, &mut cancel_requested);
        });
        if commit_requested {
            if let Some(request) = self.build_request() {
                self.open = false;
                self.last_published_preview = None;
                actions.push(GuiShellAction::AssemblyPattern(
                    GuiAssemblyPatternAction::Commit(Box::new(request)),
                ));
            }
        } else if cancel_requested || !keep_open {
            self.close(actions);
        } else {
            self.publish_preview(actions);
        }
    }

    fn consume_browser_pick(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if let Some(pick) = state.assembly_pattern_pick.as_ref()
            && pick.document == self.document.unwrap_or(0)
            && pick.seq > self.consumed_pick_seq
        {
            self.consumed_pick_seq = pick.seq;
            if self.active_selector == ActiveSelector::Component || self.seed_occurrence.is_empty()
            {
                self.seed_occurrence = pick.occurrence_name.clone();
                self.component = pick.component.clone();
            }
        }
        if let Some((seq, origin_pick)) = state.assembly_pattern_origin_pick
            && seq > self.consumed_origin_pick_seq
        {
            self.consumed_origin_pick_seq = seq;
            self.handle_origin_pick(origin_pick, actions);
        }
    }

    fn current_preview(&self) -> GuiAssemblyPatternPreview {
        let highlighted_origin_rows = self.highlighted_origin_rows();
        let circular_arrow = (self.mode == AssemblyPatternMode::Circular)
            .then_some(self.circular_axis)
            .flatten()
            .map(|axis| GuiAssemblyPatternArrow {
                axis,
                reversed: self.circular_reversed,
                center_pixel: None,
            });
        GuiAssemblyPatternPreview {
            highlighted_origin_rows,
            circular_arrow,
        }
    }

    pub(super) fn publish_preview(&mut self, actions: &mut Vec<GuiShellAction>) {
        if !self.open {
            return;
        }
        let preview = self.current_preview();
        if self.last_published_preview.as_ref() != Some(&preview) {
            self.last_published_preview = Some(preview.clone());
            actions.push(GuiShellAction::AssemblyPattern(
                GuiAssemblyPatternAction::UpdatePreview(Some(preview)),
            ));
        }
    }

    pub(super) fn can_commit(&self) -> bool {
        if self.seed_occurrence.is_empty() {
            return false;
        }
        match self.mode {
            AssemblyPatternMode::Associative => false,
            AssemblyPatternMode::Rectangular => {
                self.column_axis.is_some()
                    && parse_count(&self.column_count_text).is_some_and(|n| n >= 1)
                    && parse_positive_mm(&self.column_spacing_text).is_some()
                    && (self.row_axis.is_none()
                        || (parse_count(&self.row_count_text).is_some_and(|n| n >= 1)
                            && parse_positive_mm(&self.row_spacing_text).is_some()))
            }
            AssemblyPatternMode::Circular => {
                self.active_selector != ActiveSelector::RadiusPoint
                    && self.circular_axis.is_some()
                    && parse_count(&self.circular_count_text).is_some_and(|n| n >= 1)
                    && parse_positive_deg(&self.circular_angle_text).is_some()
            }
        }
    }

    fn build_request(&self) -> Option<GuiAssemblyPatternRequest> {
        if !self.can_commit() {
            return None;
        }
        let document = self.document?;
        Some(GuiAssemblyPatternRequest {
            document,
            edit_pattern_id: self.edit_pattern_id,
            mode: self.mode,
            seed_occurrence: self.seed_occurrence.clone(),
            component: self.component.clone(),
            column_axis: self.column_axis,
            column_count: parse_count(&self.column_count_text).unwrap_or(DEFAULT_RECTANGULAR_COUNT),
            column_spacing_mm: parse_positive_mm(&self.column_spacing_text)
                .unwrap_or(DEFAULT_RECTANGULAR_SPACING_MM),
            column_reversed: self.column_reversed,
            row_axis: self.row_axis,
            row_count: if self.row_axis.is_some() {
                parse_count(&self.row_count_text).unwrap_or(DEFAULT_RECTANGULAR_COUNT)
            } else {
                1
            },
            row_spacing_mm: parse_positive_mm(&self.row_spacing_text)
                .unwrap_or(DEFAULT_RECTANGULAR_SPACING_MM),
            row_reversed: self.row_reversed,
            circular_axis: self.circular_axis,
            circular_count: parse_count(&self.circular_count_text)
                .unwrap_or(DEFAULT_CIRCULAR_COUNT),
            circular_angle_deg: parse_positive_deg(&self.circular_angle_text)
                .unwrap_or(DEFAULT_CIRCULAR_ANGLE_DEG),
            circular_reversed: self.circular_reversed,
            circular_positioning: self.circular_positioning,
            circular_orientation: self.circular_orientation,
            circular_radius_point: self.circular_radius_point.clone(),
        })
    }
}
