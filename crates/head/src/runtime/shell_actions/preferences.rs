// SPDX-License-Identifier: GPL-2.0-only
//! Application options: the text scale, the Part options, and the visible categories (#4308).

use super::WireRequest;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{
        STARTUP_SKETCH_NONE, STARTUP_SKETCH_XY, STARTUP_SKETCH_XZ, STARTUP_SKETCH_YZ,
        StartupSketchPlane,
    },
    wire::{
        METHOD_OPTIONS_SET_GROUP, METHOD_UI_SET_OBJECT_VISIBILITY, OPTION_GROUP_PART,
        OptionGroupView, PartOptionsView, SetObjectVisibilityArgs,
    },
};
use oblikovati_command_core::PartApplicationOptions;
use oblikovati_foundation::WorkPlaneOrigin;
use oblikovati_gui::{GuiCommandState, GuiOverlayCategory, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

const STARTUP_PLANES: [(StartupSketchPlane, WorkPlaneOrigin); 3] = [
    (STARTUP_SKETCH_XY, WorkPlaneOrigin::XY),
    (STARTUP_SKETCH_XZ, WorkPlaneOrigin::XZ),
    (STARTUP_SKETCH_YZ, WorkPlaneOrigin::YZ),
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The actions of Application Options and Object Visibility; `None` for each other action.
    pub(super) fn preference_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        use GuiShellAction as A;
        Some(match action {
            A::SetUiScale(scale) => {
                self.workspace.preferences_mut().ui_scale = *scale;
                Ok(())
            }
            A::SetKeymap(prefs) => self.apply_keymap_preferences(prefs),
            A::SetMarkingMenuPreferences(changed, display) => {
                self.set_marking_menus(changed, *display)
            }
            A::SetPartOptions(options) => self.set_part_options(*options),
            A::SetOverlayVisibility(category, visible) => self.show_category(*category, *visible),
            _ => return None,
        })
    }

    fn apply_keymap_preferences(
        &mut self,
        preferences: &oblikovati_command_core::KeymapPreferences,
    ) -> Result<(), String> {
        self.workspace.change_keymap(|keymap| {
            keymap.restore_saved(&preferences.delta)?;
            keymap.enable_default_aliases(preferences.default_aliases);
            Ok(())
        })
    }

    fn set_part_options(&mut self, options: PartApplicationOptions) -> Result<(), String> {
        let group = OptionGroupView {
            group: OPTION_GROUP_PART.into(),
            part: Some(Box::new(part_options_view(options))),
            ..Default::default()
        };
        self.run_request(&WireRequest::new(METHOD_OPTIONS_SET_GROUP, &group)?)
    }

    fn show_category(&mut self, category: GuiOverlayCategory, shown: bool) -> Result<(), String> {
        let mut visibility = self.workspace.object_visibility().clone();
        let field = match category {
            GuiOverlayCategory::Sketches2D => &mut visibility.sketches,
            GuiOverlayCategory::UserWorkPlanes => &mut visibility.work_planes,
            GuiOverlayCategory::UserWorkAxes => &mut visibility.work_axes,
            GuiOverlayCategory::UserWorkPoints => &mut visibility.work_points,
        };
        *field = shown;
        let args = SetObjectVisibilityArgs { visibility };
        self.run_request(&WireRequest::new(METHOD_UI_SET_OBJECT_VISIBILITY, &args)?)
    }

    /// Copy the options into the state of this frame.
    pub(in crate::runtime) fn apply_preferences(&self, commands: &mut GuiCommandState) {
        commands.window_maximized = self.frame.window_maximized;
        let preferences = self.workspace.preferences();
        commands.keymap = Some(self.workspace.keymap().clone());
        commands.marking_menus = Some(preferences.marking_menus.clone());
        commands.marking_menu_display = preferences.marking_menu_display;
        commands.sketch_classic_menu = preferences.marking_menu_display.classic;
        commands.ui_scale = Some(self.workspace.preferences().ui_scale);
        commands.part_options = Some(part_options(self.workspace.part_options()));
        commands.object_visibility = Some(self.workspace.object_visibility().clone());
    }

    /// Open the first sketch of a new part, when the Part options name a plane for it.
    pub(super) fn open_startup_sketch(&mut self) -> Result<(), String> {
        let plane = part_options(self.workspace.part_options()).startup_sketch_plane;
        let Some((name, _)) = STARTUP_PLANES
            .iter()
            .find(|(_, origin)| Some(*origin) == plane)
        else {
            return Ok(());
        };
        self.start_sketch_on_plane(&name.0).map(|_| ())
    }
}

fn part_options(view: &PartOptionsView) -> PartApplicationOptions {
    let named = view.startup_sketch_plane.as_deref();
    let plane = STARTUP_PLANES.iter().find(|(name, _)| Some(name) == named);
    PartApplicationOptions {
        look_at_sketch_plane: view.look_at_sketch_plane.as_deref() != Some(&false),
        chamfer_flat_corners: view.chamfer_flat_corners,
        startup_sketch_plane: plane.map(|(_, origin)| *origin),
    }
}

fn part_options_view(options: PartApplicationOptions) -> PartOptionsView {
    let chosen = options.startup_sketch_plane;
    let plane = STARTUP_PLANES
        .iter()
        .find(|(_, origin)| Some(*origin) == chosen);
    let plane = plane.map_or(STARTUP_SKETCH_NONE, |(name, _)| name.clone());
    PartOptionsView {
        chamfer_flat_corners: options.chamfer_flat_corners,
        startup_sketch_plane: Some(Box::new(plane)),
        look_at_sketch_plane: Some(Box::new(options.look_at_sketch_plane)),
    }
}
