// SPDX-License-Identifier: GPL-2.0-only
//! Commands that use the selected items of a part: the Symmetric Modeling commands (#4395).

use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        METHOD_SYMMETRY_GET, METHOD_SYMMETRY_REALIZE, METHOD_SYMMETRY_SET, SymmetryRealizeArgs,
        SymmetrySetArgs, SymmetryState,
    },
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Do the work of a command that uses the selection; `false` for each other command.
    pub(in crate::runtime) fn try_selection_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        self.status_message = match command {
            "Surface.Symmetry" | "Surface.SymmetryPlane" => self.start_symmetry(command)?,
            "Surface.SuspendSymmetry" => self.suspend_symmetry()?,
            "Surface.RealizeMirror" => self.realize_symmetry()?,
            _ => return Ok(false),
        };
        Ok(true)
    }

    /// Set the symmetry plane from the selection. Symmetry without a selected plane uses the
    /// plane that the part has.
    fn start_symmetry(&mut self, command: &str) -> Result<String, String> {
        let state = self.symmetry_state()?;
        let selected = self
            .selected_model_items()
            .iter()
            .find_map(|it| plane_ref(it));
        let keeps_plane = command == "Surface.Symmetry" && !state.work_plane_ref.is_empty();
        let plane = match selected {
            Some(plane) => plane,
            None if keeps_plane => state.work_plane_ref.clone(),
            None => {
                let items = self.selected_model_items();
                return Err(format!(
                    "{command}: expected a selected plane, got {items:?}"
                ));
            }
        };
        self.set_symmetry(state, true, plane.clone())?;
        Ok(format!("Symmetry is on about {plane}"))
    }

    fn suspend_symmetry(&mut self) -> Result<String, String> {
        let state = self.symmetry_state()?;
        if !state.enabled {
            return Err("Surface.SuspendSymmetry: expected symmetry that is on, it is off".into());
        }
        let plane = state.work_plane_ref.clone();
        self.set_symmetry(state, false, plane.clone())?;
        Ok(format!("Symmetry about {plane} is suspended"))
    }

    fn realize_symmetry(&mut self) -> Result<String, String> {
        let state = self.symmetry_state()?;
        if !state.enabled {
            return Err("Surface.RealizeMirror: expected symmetry that is on, it is off".into());
        }
        self.run_wire_change(METHOD_SYMMETRY_REALIZE, &SymmetryRealizeArgs::default())?;
        Ok(format!(
            "Made the mirror body about {}",
            state.work_plane_ref
        ))
    }

    fn symmetry_state(&mut self) -> Result<SymmetryState, String> {
        self.read_reply(METHOD_SYMMETRY_GET, &EmptyObject::default())
    }

    fn set_symmetry(
        &mut self,
        state: SymmetryState,
        enabled: bool,
        work_plane_ref: String,
    ) -> Result<(), String> {
        let args = SymmetrySetArgs {
            enabled,
            work_plane_ref,
            target_body_keys: state.target_body_keys,
            collection_id: state.collection_id,
            centerline_continuity: state.centerline_continuity,
            show_zebra: state.show_zebra,
        };
        self.run_wire_change(METHOD_SYMMETRY_SET, &args)
    }
}

/// An origin plane or a work plane by its API name.
pub(in crate::runtime) fn is_plane_item(item: &str) -> bool {
    item.starts_with("plane/") || item.starts_with("origin/plane/")
}

/// The API name of a selected plane. The browser row of a work plane is a feature.
fn plane_ref(item: &str) -> Option<String> {
    if is_plane_item(item) {
        return Some(item.to_owned());
    }
    let feature = item.strip_prefix("feature:")?;
    Some(format!("plane/{feature}"))
}
