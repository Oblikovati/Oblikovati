// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `view.getClippingPlanes` and `view.setClippingPlanes`: the live section
//! planes of the viewport, apart from the Section View that a design view stores.

use super::{decode_wire_arguments, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, types::SectionPlane, wire::*};

/// The contract limits the viewport to six live planes, enough for a closed box.
const MAX_CLIPPING_PLANES: usize = 6;

/// The active planes, with a revision that tells the viewport to build its scene again.
#[derive(Clone, Debug, Default)]
pub(crate) struct LiveClippingState {
    pub(crate) view: ClippingPlanesView,
    pub(crate) revision: u64,
}

pub(super) const METHODS: &[&str] = &[
    METHOD_VIEW_GET_CLIPPING_PLANES,
    METHOD_VIEW_SET_CLIPPING_PLANES,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let clipping = &mut ws.aux.live_clipping;
    Some(match method {
        METHOD_VIEW_GET_CLIPPING_PLANES => encode_wire_reply(&clipping.view),
        METHOD_VIEW_SET_CLIPPING_PLANES => set_clipping_planes(clipping, request),
        _ => return None,
    })
}

fn set_clipping_planes(state: &mut LiveClippingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetClippingPlanesArgs =
        decode_wire_arguments(METHOD_VIEW_SET_CLIPPING_PLANES, request)?;
    let planes = args.planes.unwrap_or_default();
    if planes.len() > MAX_CLIPPING_PLANES {
        return Err(Error(format!(
            "{METHOD_VIEW_SET_CLIPPING_PLANES} planes count {}: expected at most {MAX_CLIPPING_PLANES}",
            planes.len()
        )));
    }
    for (index, plane) in planes.iter().enumerate() {
        validate_plane(index, plane)?;
    }
    state.view = ClippingPlanesView {
        planes: (!planes.is_empty()).then_some(planes),
        cap_visible: args.cap_visible,
    };
    state.revision += 1;
    encode_wire_reply(&state.view)
}

fn validate_plane(index: usize, plane: &SectionPlane) -> Result<(), Error> {
    let (o, n) = (&plane.origin, &plane.normal);
    let length = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
    let finite_origin = [o.x, o.y, o.z].iter().all(|c| c.is_finite());
    if finite_origin && length.is_normal() {
        return Ok(());
    }
    Err(Error(format!(
        "{METHOD_VIEW_SET_CLIPPING_PLANES} planes[{index}] origin [{}, {}, {}] normal [{}, {}, {}]: expected a finite origin and a nonzero finite normal",
        o.x, o.y, o.z, n.x, n.y, n.z
    )))
}

#[cfg(test)]
#[path = "live_clipping_tests.rs"]
mod tests;
