// SPDX-License-Identifier: GPL-2.0-only
//! Part option calls use the same injected owner as the desktop.
use super::*;
use oblikovati_api::types::{
    STARTUP_SKETCH_NONE, STARTUP_SKETCH_XY, STARTUP_SKETCH_XZ, STARTUP_SKETCH_YZ,
    StartupSketchPlane,
};
use oblikovati_model::application_options::{PartApplicationOptions, PartPreferenceAccess};
use oblikovati_model::feature::work_plane::WorkPlaneOrigin;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn list_owned_option_groups(&self) -> Result<Vec<u8>, Error> {
        let mut groups = Vec::new();
        if self.aux.sketch_preferences.is_some() {
            groups.push(OPTION_GROUP_SKETCH.into());
        }
        if self.aux.part_preferences.is_some() {
            groups.push(OPTION_GROUP_PART.into());
        }
        if groups.is_empty() {
            return Err(Error(
                "application options: expected an injected application preference owner".into(),
            ));
        }
        encode(&ListOptionGroupsResult {
            groups: Some(groups),
        })
    }
    pub(super) fn is_part_option_request(
        &self,
        method: &str,
        request: &[u8],
    ) -> Result<bool, Error> {
        let group = match method {
            METHOD_OPTIONS_GET_GROUP => decode::<GetOptionGroupArgs>(method, request)?.group,
            METHOD_OPTIONS_SET_GROUP => decode::<OptionGroupView>(method, request)?.group,
            _ => {
                return Err(Error(format!(
                    "application option method {method:?}: expected get, set, or list"
                )));
            }
        };
        Ok(group == OPTION_GROUP_PART)
    }
    pub(super) fn part_option_command(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let store = self.aux.part_preferences.as_deref_mut().ok_or_else(|| {
            Error(format!(
                "part option call {method:?}: expected an injected application preference owner"
            ))
        })?;
        match method {
            METHOD_OPTIONS_GET_GROUP => encode(&part_view(store.part_options())),
            METHOD_OPTIONS_SET_GROUP => write_part_view(store, decode(method, request)?),
            _ => Err(Error(format!(
                "part option method {method:?}: expected get or set"
            ))),
        }
    }
}
fn part_view(options: PartApplicationOptions) -> OptionGroupView {
    OptionGroupView {
        group: OPTION_GROUP_PART.into(),
        part: Some(Box::new(PartOptionsView {
            chamfer_flat_corners: options.chamfer_flat_corners,
            look_at_sketch_plane: Some(Box::new(options.look_at_sketch_plane)),
            startup_sketch_plane: Some(Box::new(startup_plane_view(options.startup_sketch_plane))),
        })),
        ..Default::default()
    }
}
fn write_part_view(
    store: &mut dyn PartPreferenceAccess,
    request: OptionGroupView,
) -> Result<Vec<u8>, Error> {
    if request.general.is_some()
        || request.display.is_some()
        || request.sketch.is_some()
        || request.save.is_some()
    {
        return Err(Error(format!(
            "part option request {:?}: expected only the part payload",
            request.group
        )));
    }
    let view = request.part.ok_or_else(|| {
        Error(format!(
            "part option request {:?}: expected a part payload",
            request.group
        ))
    })?;
    let current = store.part_options();
    let next = PartApplicationOptions {
        chamfer_flat_corners: view.chamfer_flat_corners,
        look_at_sketch_plane: view
            .look_at_sketch_plane
            .as_deref()
            .copied()
            .unwrap_or(current.look_at_sketch_plane),
        startup_sketch_plane: match view.startup_sketch_plane.as_deref() {
            Some(plane) => parse_startup_plane(plane)?,
            None => current.startup_sketch_plane,
        },
    };
    let reply = encode(&OKResult { ok: true })?;
    if next != current {
        store.set_part_options(next).map_err(Error)?;
    }
    Ok(reply)
}

fn startup_plane_view(plane: Option<WorkPlaneOrigin>) -> StartupSketchPlane {
    match plane {
        None => STARTUP_SKETCH_NONE,
        Some(WorkPlaneOrigin::XY) => STARTUP_SKETCH_XY,
        Some(WorkPlaneOrigin::YZ) => STARTUP_SKETCH_YZ,
        Some(WorkPlaneOrigin::XZ) => STARTUP_SKETCH_XZ,
    }
}

fn parse_startup_plane(plane: &StartupSketchPlane) -> Result<Option<WorkPlaneOrigin>, Error> {
    for (known, mapped) in [
        (STARTUP_SKETCH_NONE, None),
        (STARTUP_SKETCH_XY, Some(WorkPlaneOrigin::XY)),
        (STARTUP_SKETCH_YZ, Some(WorkPlaneOrigin::YZ)),
        (STARTUP_SKETCH_XZ, Some(WorkPlaneOrigin::XZ)),
    ] {
        if *plane == known {
            return Ok(mapped);
        }
    }
    Err(Error(format!(
        "startup sketch plane {:?}: expected none, xy, yz, or xz",
        plane.0
    )))
}
