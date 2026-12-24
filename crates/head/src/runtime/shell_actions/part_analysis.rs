// SPDX-License-Identifier: GPL-2.0-only
//! Commands that use the selected items of a part: Measure, and the Symmetric Modeling commands
//! (#4395).

use super::requests::WireRequest;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        METHOD_ANALYSIS_MEASURE, METHOD_MODEL_REFERENCE_KEYS, METHOD_SYMMETRY_GET,
        METHOD_SYMMETRY_REALIZE, METHOD_SYMMETRY_SET, MeasureArgs, MeasureResult,
        ReferenceKeysResult, SymmetryRealizeArgs, SymmetrySetArgs, SymmetryState,
    },
};
use oblikovati_workspace::DocumentFiles;
use serde::{Serialize, de::DeserializeOwned};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Do the work of a command that uses the selection; `false` for each other command.
    pub(in crate::runtime) fn try_selection_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        self.status_message = match command {
            "Inspect.Measure" => self.measure_selection()?,
            "Surface.Symmetry" | "Surface.SymmetryPlane" => self.start_symmetry(command)?,
            "Surface.SuspendSymmetry" => self.suspend_symmetry()?,
            "Surface.RealizeMirror" => self.realize_symmetry()?,
            _ => return Ok(false),
        };
        Ok(true)
    }

    /// Measure one selected face or edge, or the smallest distance between two of them.
    fn measure_selection(&mut self) -> Result<String, String> {
        let items = self.selected_model_items().to_vec();
        let (kind, name, first, second) = match items.as_slice() {
            [item] if item.starts_with("face:") => ("area", "Area", item, None),
            [item] if item.starts_with("edge:") => ("length", "Length", item, None),
            [first, second] => ("minDistance", "Minimum distance", first, Some(second)),
            _ => return Err(measure_refusal(&items)),
        };
        let (body, first) = self.body_of(first)?;
        let mut args = MeasureArgs {
            body_index: body,
            type_: kind.into(),
            key_a: first,
            ..MeasureArgs::default()
        };
        if let Some(second) = second {
            let (other, key) = self.body_of(second)?;
            if other != body {
                return Err(format!(
                    "Measure: expected two items of one body, got bodies {body} and {other}"
                ));
            }
            args.key_b = key;
        }
        let found: MeasureResult = self.read_reply(METHOD_ANALYSIS_MEASURE, &args)?;
        Ok(format!("{name}: {} {}", rounded(found.value), found.unit))
    }

    /// The index of the body that has the selected face or edge, and the key of this item.
    fn body_of(&mut self, item: &str) -> Result<(i64, String), String> {
        let refuse = || measure_refusal(std::slice::from_ref(&item.to_owned()));
        let (kind, key) = item.split_once(':').ok_or_else(refuse)?;
        let keys: ReferenceKeysResult =
            self.read_reply(METHOD_MODEL_REFERENCE_KEYS, &EmptyObject::default())?;
        let bodies = keys.bodies.unwrap_or_default();
        let place = bodies.iter().position(|body| {
            let entities = match kind {
                "face" => body.faces.as_ref(),
                "edge" => body.edges.as_ref(),
                _ => None,
            };
            entities.is_some_and(|all| all.iter().any(|entity| entity.key == key))
        });
        let index = place.and_then(|place| i64::try_from(place).ok());
        Ok((index.ok_or_else(refuse)?, key.to_owned()))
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

    fn read_reply<T: DeserializeOwned>(
        &mut self,
        method: &'static str,
        args: &impl Serialize,
    ) -> Result<T, String> {
        let reply = self.request_reply(&WireRequest::new(method, args)?)?;
        serde_json::from_slice(&reply).map_err(|cause| format!("{method} reply: {cause}"))
    }
}

fn measure_refusal(items: &[String]) -> String {
    format!("Measure: expected one or two selected faces or edges, got {items:?}")
}

/// The API name of a selected plane. The browser row of a work plane is a feature.
fn plane_ref(item: &str) -> Option<String> {
    if item.starts_with("plane/") || item.starts_with("origin/plane/") {
        return Some(item.to_owned());
    }
    let feature = item.strip_prefix("feature:")?;
    Some(format!("plane/{feature}"))
}

/// Three decimals, without zeros at the end.
fn rounded(value: f64) -> String {
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}
