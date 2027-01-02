// SPDX-License-Identifier: GPL-2.0-only
//! The configured marking menu at the right mouse button in a part and in its sketches (#4422).

use super::{
    DesktopRuntime,
    selected_item_menu::face_sector_row,
    shell_actions::{command_names, sheet_tools::SheetMenu},
    sketch_menu::cancel_sectors,
};
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, Environment, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT},
    wire::MarkingMenuView,
};
use oblikovati_command_core::{MarkingMenuDisplay, MarkingMenuOverflow};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{
    GuiMarkingSector, GuiShellAction, GuiViewportMenu, GuiViewportMenuRow, marking_commands,
};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// What the menu at the cursor is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OpenMenu {
    Environment(Environment),
    /// The sizes that the active Dimension tool can measure.
    Measure,
    /// What a click in the open sketch selects first.
    Priority,
    /// The controls of the active Line command.
    Line,
    /// The controls of the active pattern command of a 2D sketch.
    SketchPattern,
    /// The controls of the active Offset command.
    Offset,
    /// The controls of the active relation command.
    Relation,
    /// OK and Cancel of Close Loop.
    CloseLoop,
    /// The controls of the active Copy, Rotate, Scale, or Stretch command.
    Transform,
    /// The controls of the active Trim, Extend, or Split command.
    Trim,
    /// The snap controls of an active command that places geometry: a 2D spline or a block.
    SnapControls,
    /// The controls of the command that adds points to a spline.
    SplineInsert,
    /// OK and Cancel of Project Geometry.
    Projection,
    /// OK, Flip Axis, and Cancel of Edit Coordinate System.
    SketchFrame,
    Assembly,
    /// The controls of the component that follows the cursor.
    Placement,
    /// The commands for a view on a sheet, or for the drawing command that runs.
    Sheet,
}

/// The menu that is open, or that was open last.
#[derive(Default)]
pub(super) struct ViewportMenuState {
    token: u64,
    open: Option<OpenMenu>,
    /// Where the user pressed the right button. A drag to a command must not change the item.
    pub(super) pressed_at: Option<[i32; 2]>,
    /// The relation under the cursor when the menu opened.
    pub(super) relation: Option<u64>,
    sheet: SheetMenu,
}

impl ViewportMenuState {
    pub(super) fn show(&mut self, menu: OpenMenu, relation: Option<u64>) {
        self.token += 1;
        self.open = Some(menu);
        self.relation = relation;
    }

    /// Open the menu of a sheet, which was made for the item under the pointer.
    pub(super) fn show_on_sheet(&mut self, menu: SheetMenu) {
        self.show(OpenMenu::Sheet, None);
        self.sheet = menu;
    }

    /// Close the menu; false when it was closed.
    pub(super) fn close(&mut self) -> bool {
        self.open.take().is_some()
    }

    /// Close the menu and return the variant that was open, if any.
    pub(super) fn take_open(&mut self) -> Option<OpenMenu> {
        self.open.take()
    }

    /// True when Escape in the open menu also ends its command.
    pub(super) fn ends_its_tool(&self) -> bool {
        let menu = self.open;
        matches!(
            menu,
            Some(
                OpenMenu::Trim
                    | OpenMenu::SplineInsert
                    | OpenMenu::Projection
                    | OpenMenu::SketchFrame
            )
        )
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the menu of the part or of its 3D sketch, after the click selected the item under the
    /// cursor. The menu of a 2D sketch opens when the user lets go of the button.
    pub(super) fn open_part_menu(&mut self) {
        let environment = self.menu_environment();
        if let Some(environment) = environment.filter(|it| *it != SKETCH_ENVIRONMENT) {
            let menu = OpenMenu::Environment(environment);
            let relation = self.selected_spatial_mark();
            self.frame.viewport_menu.show(menu, relation);
        }
    }

    /// The environment that has a menu now; a tool or a panel keeps the mouse for itself.
    fn menu_environment(&self) -> Option<Environment> {
        if self.marks_take_the_mouse() {
            return Some(SKETCH_ENVIRONMENT);
        }
        let is_free = self.workspace.repl().active_tool().is_none()
            && !self.shell.property_panel().is_open()
            && self.sketch3d_panels.active_panel().is_none()
            && self.active_sketch().is_none();
        let environment = self.workspace.active_environment();
        let has_menu = [BASE_ENVIRONMENT, SKETCH3_D_ENVIRONMENT].contains(&environment);
        (is_free && has_menu && self.is_active_part()).then_some(environment)
    }

    pub(super) fn viewport_menu(&self) -> Option<GuiViewportMenu> {
        let open = self.frame.viewport_menu.open?;
        if let Some(menu) = self.active_tool_menu(open) {
            return Some(menu);
        }
        let rows = match open {
            OpenMenu::Environment(environment) => return self.environment_menu(environment),
            OpenMenu::Measure => self.measure_rows(),
            OpenMenu::Relation => self.relation_tool_rows(),
            OpenMenu::Priority if self.marks_take_the_mouse() => self.priority_rows(),
            OpenMenu::Assembly => return self.assembly_menu(),
            OpenMenu::Sheet => return self.sheet_menu(),
            _ => Vec::new(),
        };
        (!rows.is_empty()).then(|| self.menu_of(Vec::new(), rows))
    }

    fn active_tool_menu(&self, open: OpenMenu) -> Option<GuiViewportMenu> {
        match open {
            OpenMenu::Line if self.line_is_active() => {
                Some(self.menu_of(self.line_sectors(), self.line_rows()))
            }
            OpenMenu::Trim if self.trim_tool_is_active() => {
                Some(self.menu_of(cancel_sectors("Cancel (ESC)"), self.trim_rows()))
            }
            OpenMenu::SnapControls if self.has_snap_menu() => {
                Some(self.menu_of(cancel_sectors("Cancel (ESC)"), self.snap_control_rows()))
            }
            OpenMenu::SplineInsert if self.spline_insert_is_active() => {
                Some(self.menu_of(cancel_sectors("Cancel Esc"), Vec::new()))
            }
            _ => self.panel_command_menu(open),
        }
    }

    /// The menu of a command that also has a panel or a component at the cursor.
    fn panel_command_menu(&self, open: OpenMenu) -> Option<GuiViewportMenu> {
        match open {
            OpenMenu::Projection if self.takes_projection_sources() => {
                Some(self.menu_of(cancel_sectors("Cancel (ESC)"), Vec::new()))
            }
            OpenMenu::Placement if self.places_component() => {
                Some(self.menu_of(self.placement_sectors(), self.view_and_help_rows()))
            }
            OpenMenu::SketchPattern if self.sketch_pattern_is_active() => {
                Some(self.menu_of(self.pattern_sectors(), self.pattern_rows()))
            }
            OpenMenu::CloseLoop => self.close_loop_is_active().then(|| self.close_loop_menu()),
            OpenMenu::Offset if self.offset_is_active() => {
                Some(self.menu_of(self.offset_sectors(), self.offset_rows()))
            }
            OpenMenu::SketchFrame => self.edits_sketch_frame().then(|| self.sketch_frame_menu()),
            OpenMenu::Transform => self.transform_is_active().then(|| self.transform_menu()),
            _ => None,
        }
    }

    fn sheet_menu(&self) -> Option<GuiViewportMenu> {
        let (sectors, rows) = self.frame.viewport_menu.sheet.clone();
        (!sectors.is_empty() || !rows.is_empty()).then(|| self.menu_of(sectors, rows))
    }

    fn assembly_menu(&self) -> Option<GuiViewportMenu> {
        let is_shown = self.is_active_kind(DocumentKind::Assembly) && !self.places_component();
        is_shown.then(|| self.menu_of(self.assembly_sectors(), self.assembly_rows()))
    }

    pub(super) fn menu_of(
        &self,
        sectors: Vec<GuiMarkingSector>,
        rows: Vec<GuiViewportMenuRow>,
    ) -> GuiViewportMenu {
        GuiViewportMenu {
            token: self.frame.viewport_menu.token,
            sectors,
            rows,
        }
    }

    fn environment_menu(&self, environment: Environment) -> Option<GuiViewportMenu> {
        if self.menu_environment() != Some(environment) {
            return None;
        }
        let preferences = self.workspace.preferences();
        let menu = preferences.marking_menus.get(environment);
        Some(GuiViewportMenu {
            token: self.frame.viewport_menu.token,
            sectors: self.marking_sectors(&menu),
            rows: self.menu_rows(&menu, preferences.marking_menu_display.overflow),
        })
    }

    fn marking_sectors(&self, menu: &MarkingMenuView) -> Vec<GuiMarkingSector> {
        let items = menu.quadrants.iter().flatten();
        let of_face = menu.environment == BASE_ENVIRONMENT && self.has_selected_face();
        let sectors = items.map(|item| {
            let face_row = of_face.then(|| face_sector_row(&item.command_id)).flatten();
            let row = || self.command_row(menu.environment, &item.command_id);
            GuiMarkingSector {
                quadrant: item.quadrant.0,
                row: face_row.unwrap_or_else(row),
            }
        });
        sectors.collect()
    }

    fn menu_rows(
        &self,
        menu: &MarkingMenuView,
        overflow: MarkingMenuOverflow,
    ) -> Vec<GuiViewportMenuRow> {
        if overflow == MarkingMenuOverflow::RadialOnly {
            return Vec::new();
        }
        let configured = menu.overflow.iter().flatten();
        let mut rows: Vec<_> = configured
            .map(|command| self.command_row(menu.environment, command))
            .collect();
        if overflow == MarkingMenuOverflow::Full {
            rows.extend(self.environment_extra_rows(menu.environment));
        }
        rows
    }

    fn environment_extra_rows(&self, environment: Environment) -> Vec<GuiViewportMenuRow> {
        match environment {
            BASE_ENVIRONMENT => self.selected_item_rows(),
            SKETCH_ENVIRONMENT => self.sketch_menu_rows(),
            SKETCH3_D_ENVIRONMENT => self.spatial_mark_rows(),
            _ => Vec::new(),
        }
    }

    /// The row of a command that the user chose; a command without work in this version is gray.
    pub(super) fn command_row(
        &self,
        environment: Environment,
        command: &str,
    ) -> GuiViewportMenuRow {
        let catalog = self.workspace.repl().catalog();
        let known = catalog.resolve_id_or_alias(command);
        let mut names = marking_commands(environment).iter();
        let name = names.find(|(id, _)| *id == command).map(|(_, name)| *name);
        let label = name.or(known.map(|known| known.display_name.as_str()));
        let ready = known.is_none_or(|known| known.is_enabled_for(&catalog.catalog_state()));
        let action = GuiShellAction::RunCommand(command.to_owned());
        GuiViewportMenuRow {
            enabled: ready && !command_names::is_unavailable(command),
            ..GuiViewportMenuRow::new(label.unwrap_or(command), action)
        }
    }

    /// Store the changed menus and the presentation together; a refused menu changes nothing.
    pub(super) fn set_marking_menus(
        &mut self,
        changed: &[MarkingMenuView],
        display: MarkingMenuDisplay,
    ) -> Result<(), String> {
        let preferences = self.workspace.preferences_mut();
        let mut menus = preferences.marking_menus.as_ref().clone();
        for menu in changed {
            menus.set(menu.clone())?;
        }
        preferences.marking_menus = Arc::new(menus);
        preferences.marking_menu_display = display;
        Ok(())
    }
}
