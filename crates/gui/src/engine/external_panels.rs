// SPDX-License-Identifier: GPL-2.0-only
//! Draw host-owned tool content through persistent presentation lifecycles.
use super::*;

pub(super) fn draw(
    docks: &crate::external_dock_window::ExternalDockWindows,
    ui: &imgui::Ui,
    state: &GuiCommandState,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::sketch::move_tool::panel(ui, state, precise, actions, &docks.sketch_move);
    crate::sketch::copy_tool::panel(ui, state, precise, actions, &docks.sketch_copy);
    crate::sketch::rotate_tool::panel(
        ui,
        state,
        precise,
        parameters,
        actions,
        &docks.sketch_rotate,
    );
    crate::sketch::scale_tool::panel(ui, state, precise, parameters, actions, &docks.sketch_scale);
    crate::sketch::stretch_tool::panel(ui, state, precise, actions, &docks.sketch_stretch);
    crate::sketch::mirror_tool::panel(ui, state, actions, &docks.sketch_mirror);
    crate::sketch::circular_pattern_tool::panel(ui, state, actions, &docks.sketch_circular_pattern);
    crate::sketch::chamfer::panel(ui, state, parameters, actions, &docks.sketch_chamfer);
    crate::sketch::fillet::panel(ui, state, parameters, actions, &docks.sketch_fillet);
    crate::sketch::polygon::panel(
        ui,
        state,
        parameters,
        actions,
        &docks.sketch_polygon,
        &docks.polygon_size_token,
    );
    crate::sketch::auto_dimension::panel(ui, state, actions, &docks.auto_dimension);
    crate::sketch::inspect::measure_panel(ui, state, actions, &docks.measure);
    crate::face_properties::draw(ui, state, actions, &docks.face);
    crate::sketch::region_properties::panel(ui, state, actions, &docks.region);
    crate::sketch::sketch_doctor::panel::draw(ui, state, actions, &docks.sketch_doctor);
    crate::sketch::equation_curve::draw(ui, state, actions);
    crate::sketch::image_overlay::draw(ui, state);
    crate::sketch::image_dialog::draw(ui, state, actions);
    crate::sketch::image_properties::draw(ui, state, actions);
}
