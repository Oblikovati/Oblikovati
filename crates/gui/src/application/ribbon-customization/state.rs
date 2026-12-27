// SPDX-License-Identifier: GPL-2.0-only
//! Session-local applied commands and a separate editable draft per ribbon tab.
use super::Category;
pub(super) use super::catalog_bridge::{all_commands, from_xml_id};
use crate::{GuiSketchConstraint, GuiSketchTool};
use crate::{application::viewport_orientation::ZoomAction, ribbon::RibbonTab};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Separator,
    Drawing2D,
    Pdf3D,
    ExportPdf3D,
    ZParallel,
    Sketches,
    Annotations,
    Tool(GuiSketchTool),
    Constraint(GuiSketchConstraint),
    Dimension,
    Measure,
    CancelSketch,
    FinishSketch,
    Zoom(ZoomAction),
}
impl Command {
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Separator => "separator",
            Self::Drawing2D => "drawing-2d",
            Self::Pdf3D => "pdf-3d",
            Self::ExportPdf3D => "export-pdf-3d",
            Self::ZParallel => "constraint-z-parallel",
            Self::Sketches => "sketch-visibility",
            Self::Annotations => "annotations-visibility",
            Self::Measure => "measure",
            Self::Dimension => "dimension",
            Self::CancelSketch => "sketch-cancel",
            Self::FinishSketch => "sketch-finish",
            Self::Zoom(ZoomAction::Zoom) => "view-zoom",
            Self::Zoom(ZoomAction::All) => "view-zoom-all",
            Self::Zoom(ZoomAction::Window) => "view-zoom-window",
            Self::Zoom(ZoomAction::Selected) => "view-zoom-selected",
            Self::Tool(tool) => match tool {
                GuiSketchTool::Line => "sketch-line",
                GuiSketchTool::MidpointLine => "sketch-midpoint-line",
                GuiSketchTool::Rectangle => "sketch-rectangle",
                GuiSketchTool::Circle => "sketch-circle",
                GuiSketchTool::Point => "sketch-point",
                GuiSketchTool::CenterPointArc => "sketch-center-arc",
                GuiSketchTool::Ellipse => "sketch-ellipse",
                GuiSketchTool::Fillet => "sketch-fillet",
                GuiSketchTool::Chamfer => "sketch-chamfer",
                GuiSketchTool::Text => "sketch-text",
                GuiSketchTool::GeometryText => "sketch-geometry-text",
                GuiSketchTool::CenterRectangle => "sketch-center-rectangle",
                GuiSketchTool::ThreePointRectangle => "sketch-three-point-rectangle",
                GuiSketchTool::ThreePointCenterRectangle => "sketch-three-point-center-rectangle",
                GuiSketchTool::ThreePointCircle => "sketch-three-point-circle",
                GuiSketchTool::TangentCircle => "sketch-tangent-circle",
                GuiSketchTool::ThreePointArc => "sketch-three-point-arc",
                GuiSketchTool::TangentArc => "sketch-tangent-arc",
                GuiSketchTool::SplineInterpolation => "sketch-spline-interpolation",
                GuiSketchTool::SplineControlVertex => "sketch-spline-control-vertex",
                GuiSketchTool::BridgeCurve => "sketch-bridge-curve",
                GuiSketchTool::Polygon => "sketch-polygon",
                GuiSketchTool::SlotCenterToCenter => "sketch-slot-center-to-center",
                GuiSketchTool::SlotOverall => "sketch-slot-overall",
                GuiSketchTool::SlotCenterPoint => "sketch-slot-center-point",
                GuiSketchTool::SlotArc => "sketch-slot-arc",
                GuiSketchTool::SlotCenterPointArc => "sketch-slot-center-point-arc",
                GuiSketchTool::EquationCurve => "sketch-equation-curve",
            },
            Self::Constraint(constraint) => match constraint {
                GuiSketchConstraint::Horizontal => "constraint-horizontal",
                GuiSketchConstraint::Vertical => "constraint-vertical",
                GuiSketchConstraint::Coincident => "constraint-coincident",
                GuiSketchConstraint::Fix => "constraint-fix",
                GuiSketchConstraint::Parallel => "constraint-parallel",
                GuiSketchConstraint::Perpendicular => "constraint-perpendicular",
                GuiSketchConstraint::Collinear => "constraint-collinear",
                GuiSketchConstraint::Equal => "constraint-equal",
                GuiSketchConstraint::Concentric => "constraint-concentric",
                GuiSketchConstraint::Tangent => "constraint-tangent",
                GuiSketchConstraint::Symmetric => "constraint-symmetric",
                GuiSketchConstraint::Smooth => "constraint-smooth",
            },
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Separator => "<Separator>",
            Self::Drawing2D => "2-D Drawing",
            Self::Pdf3D => "3D PDF",
            Self::ExportPdf3D => "3D PDF Export",
            Self::ZParallel => "Z Parallel",
            Self::Sketches => "2D Sketches",
            Self::Annotations => "3D Annotations",
            Self::Tool(GuiSketchTool::Circle) => "Circle (Center Point)",
            Self::Tool(tool) => tool.label(),
            Self::Constraint(constraint) => constraint.label(),
            Self::Dimension => "Dimension",
            Self::Measure => "Measure",
            Self::CancelSketch => "Cancel Sketch",
            Self::FinishSketch => "Finish Sketch",
            Self::Zoom(zoom) => zoom.label(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    pub command: Command,
    pub large: bool,
    pub text: bool,
    pub expanded: bool,
}
#[derive(Clone, Copy, Default)]
enum SourceSelection {
    #[default]
    Ordinary,
    Range(usize),
    Visible,
}

#[derive(Default)]
pub(super) struct Draft {
    applied: BTreeMap<RibbonTab, Vec<Entry>>,
    staged: BTreeMap<RibbonTab, Vec<Entry>>,
    removed: BTreeMap<RibbonTab, Vec<Entry>>,
    changed_tabs: BTreeSet<RibbonTab>,
    // Keep the panel's group title in place until the editor closes.
    pub(super) retained_panels: BTreeSet<RibbonTab>,
    pub target: RibbonTab,
    pub source: Option<Command>,
    pub source_extra: Vec<Command>,
    source_selection: SourceSelection,
    pub selected: Option<usize>,
    pub target_extra: BTreeSet<usize>,
    target_extent: Option<usize>,
    pub category: Category,
    pub source_descending: bool,
}
impl Draft {
    pub fn load_applied(&mut self, settings: BTreeMap<RibbonTab, Vec<Entry>>) {
        self.applied = settings;
        self.open(self.target);
    }
    pub fn open(&mut self, target: RibbonTab) {
        self.staged = self.applied.clone();
        self.removed.clear();
        self.changed_tabs.clear();
        self.retained_panels.clear();
        self.target = target;
        self.source = None;
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        self.selected = None;
        self.target_extra.clear();
        self.target_extent = None;
        self.category = Category::All;
        self.source_descending = false;
    }
    pub fn rows(&self) -> &[Entry] {
        self.staged.get(&self.target).map_or(&[], Vec::as_slice)
    }
    pub fn applied(&self, tab: RibbonTab) -> &[Entry] {
        self.applied.get(&tab).map_or(&[], Vec::as_slice)
    }
    #[cfg(test)]
    pub(super) fn applied_mut(&mut self, tab: RibbonTab, entries: Vec<Entry>) {
        self.applied.insert(tab, entries);
    }
    pub fn snapshot(&self) -> &BTreeMap<RibbonTab, Vec<Entry>> {
        &self.staged
    }
    pub fn applied_snapshot(&self) -> &BTreeMap<RibbonTab, Vec<Entry>> {
        &self.applied
    }
    pub fn relocate(&mut self, tab: RibbonTab, command: Command, expanded: bool) {
        for lists in [&mut self.applied, &mut self.staged, &mut self.removed] {
            if let Some(entries) = lists.get_mut(&tab) {
                for entry in entries.iter_mut().filter(|entry| entry.command == command) {
                    entry.expanded = expanded;
                }
            }
        }
    }
    pub fn import(&mut self, staged: BTreeMap<RibbonTab, Vec<Entry>>) {
        self.changed_tabs.extend(self.staged.keys().copied());
        self.changed_tabs.extend(staged.keys().copied());
        self.changed_tabs.extend(self.applied.keys().copied());
        self.changed_tabs.insert(self.target);
        self.staged = staged;
        self.removed.clear();
        self.selected = None;
        self.target_extra.clear();
        self.target_extent = None;
        self.source = None;
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        self.normalize();
    }
    pub fn changed(&self) -> bool {
        !self.changed_tabs.is_empty()
    }
    pub fn target_changed(&self) -> bool {
        self.changed_tabs.contains(&self.target)
    }
    pub fn switch(&mut self, target: RibbonTab) {
        self.target = target;
        self.selected = None;
        self.target_extra.clear();
        self.target_extent = None;
        let mut additional = std::mem::take(&mut self.source_extra);
        additional.retain(|command| self.available(*command));
        self.source = self.source.filter(|command| self.available(*command));
        if self.source.is_none() && !additional.is_empty() {
            self.source = Some(additional.remove(0));
        }
        self.source_extra = additional;
        self.source_selection = SourceSelection::Ordinary;
    }
    pub fn available(&self, command: Command) -> bool {
        (command == Command::Separator || !self.rows().iter().any(|row| row.command == command))
            && self.category.contains(command)
    }
    pub fn set_category(&mut self, category: Category) {
        self.category = category;
        self.source = self.source.map(|command| {
            if self.available(command) {
                command
            } else {
                Command::Separator
            }
        });
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
    }
    pub fn available_commands(&self) -> Vec<Command> {
        let mut commands: Vec<_> = all_commands()
            .into_iter()
            .filter(|command| self.available(*command))
            .collect();
        commands.sort_by(|left, right| {
            match (*left == Command::Separator, *right == Command::Separator) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ if self.source_descending => sort_name(*right).cmp(&sort_name(*left)),
                _ => sort_name(*left).cmp(&sort_name(*right)),
            }
        });
        commands
    }
    pub fn reverse_source_order(&mut self) {
        self.source_descending = !self.source_descending;
        if let SourceSelection::Range(_) = self.source_selection {
            self.source_selection = SourceSelection::Ordinary;
        }
    }
    pub fn add(&mut self) {
        let Some(command) = self.source.filter(|command| self.available(*command)) else {
            return;
        };
        let available = self.available_commands();
        let mut commands: Vec<_> = available
            .iter()
            .copied()
            .filter(|candidate| *candidate == command || self.source_extra.contains(candidate))
            .collect();
        // Ctrl+A retains a focused row as the first entry of the transfer.
        if let SourceSelection::Visible = self.source_selection
            && let Some(anchor) = commands.iter().position(|candidate| *candidate == command)
        {
            commands[..=anchor].rotate_right(1);
        }
        let index = self.selected.map_or(self.rows().len(), |index| {
            (index + 1).min(self.rows().len())
        });
        let entries: Vec<_> = commands
            .iter()
            .map(|command| self.restore_or_default(*command))
            .collect();
        let rows = self.staged.entry(self.target).or_default();
        for (offset, entry) in entries.into_iter().enumerate() {
            rows.insert(index + offset, entry);
        }
        self.selected = Some(index);
        self.target_extra = (index + 1..index + commands.len()).collect();
        self.target_extent = Some(index + commands.len() - 1);
        self.mark_changed();
        let successor = if commands.len() == 1 {
            available
                .into_iter()
                .skip_while(|item| *item != command)
                .nth(1)
        } else {
            None
        };
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        if command != Command::Separator {
            self.source = successor;
        }
    }
    pub fn remove(&mut self) {
        let Some(index) = self.selected.filter(|index| *index < self.rows().len()) else {
            return;
        };
        let Some(rows) = self.staged.get_mut(&self.target) else {
            return;
        };
        let mut indices = self.target_extra.clone();
        indices.insert(index);
        let mut removed = Vec::new();
        for selected in indices.iter().rev() {
            if *selected < rows.len() {
                removed.push(rows.remove(*selected));
            }
        }
        let next = index - indices.range(..index).count();
        self.selected = (!rows.is_empty()).then_some(next.min(rows.len().saturating_sub(1)));
        self.target_extra.clear();
        self.target_extent = None;
        removed.reverse();
        let first = removed.first().map(|entry| entry.command);
        self.removed.entry(self.target).or_default().extend(removed);
        self.source = first.filter(|command| self.available(*command));
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        self.mark_changed();
        self.normalize();
    }
    pub fn move_selected(&mut self, delta: isize) {
        if !self.target_extra.is_empty() {
            return;
        }
        let Some(index) = self.selected else {
            return;
        };
        let Some(next) = index
            .checked_add_signed(delta)
            .filter(|next| *next < self.rows().len())
        else {
            return;
        };
        let Some(rows) = self.staged.get_mut(&self.target) else {
            return;
        };
        rows.swap(index, next);
        self.selected = Some(next);
        self.target_extent = None;
        self.mark_changed();
    }
    pub fn set_options(&mut self, index: usize, large: bool, text: bool) {
        let Some(entry) = self
            .staged
            .get_mut(&self.target)
            .and_then(|rows| rows.get_mut(index))
        else {
            return;
        };
        if entry.large != large || entry.text != text {
            entry.large = large;
            entry.text = text;
            self.mark_changed();
        }
    }
    pub fn apply(&mut self) {
        self.normalize();
        self.retained_panels
            .extend(self.applied.iter().filter_map(|(tab, entries)| {
                entries
                    .iter()
                    .any(|entry| entry.command != Command::Separator)
                    .then_some(*tab)
            }));
        self.applied = self.staged.clone();
        self.changed_tabs.clear();
        self.removed.clear();
    }
    pub fn mark_changed(&mut self) {
        self.changed_tabs.insert(self.target);
    }
    pub fn reset_source_selection(&mut self, command: Command) {
        self.source = Some(command);
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
    }
    pub fn reset_target_selection(&mut self, index: usize) {
        self.selected = Some(index);
        self.target_extra.clear();
        self.target_extent = None;
    }
    pub fn select_visible_source(&mut self, visible: &[Command]) {
        let Some(first) = visible.first().copied() else {
            return;
        };
        let anchor = self
            .source
            .filter(|command| visible.contains(command))
            .unwrap_or(first);
        self.source = Some(anchor);
        self.source_extra = visible
            .iter()
            .copied()
            .filter(|command| *command != anchor)
            .collect();
        self.source_selection = SourceSelection::Visible;
    }
    pub fn select_all_target(&mut self) {
        let count = self.rows().len();
        if count == 0 {
            return;
        }
        let anchor = self.selected.filter(|index| *index < count).unwrap_or(0);
        self.selected = Some(anchor);
        self.target_extra = (0..count).filter(|index| *index != anchor).collect();
        self.target_extent = None;
    }
    pub fn extend_source(&mut self, direction: isize) {
        let Some(anchor) = self.source else {
            return;
        };
        let available = self.available_commands();
        let Some(index) = available.iter().position(|command| *command == anchor) else {
            return;
        };
        let extent = match self.source_selection {
            SourceSelection::Range(extent) => extent,
            _ => index,
        };
        let Some(next) = extent
            .checked_add_signed(direction)
            .filter(|next| *next < available.len())
        else {
            return;
        };
        self.source_selection = SourceSelection::Range(next);
        self.source_extra = (index.min(next)..=index.max(next))
            .filter(|item| *item != index)
            .map(|item| available[item])
            .collect();
    }
    pub fn extend_target(&mut self, direction: isize) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(next) = self
            .target_extent
            .unwrap_or(index)
            .checked_add_signed(direction)
            .filter(|next| *next < self.rows().len())
        else {
            return;
        };
        self.target_extent = Some(next);
        self.target_extra = (index.min(next)..=index.max(next))
            .filter(|item| *item != index)
            .collect();
    }
    fn normalize(&mut self) {
        self.staged.retain(|_, entries| !entries.is_empty());
    }
    fn restore_or_default(&mut self, command: Command) -> Entry {
        if let Some(entries) = self.removed.get_mut(&self.target)
            && let Some(index) = entries.iter().position(|entry| entry.command == command)
        {
            return entries.remove(index);
        }
        Entry {
            command,
            large: false,
            text: false,
            expanded: false,
        }
    }
}

fn sort_name(command: Command) -> String {
    command
        .label()
        .chars()
        .filter(|character| character.is_alphanumeric() || *character == ' ')
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
