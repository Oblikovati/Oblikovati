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
    let clipping = &mut ws.live_clipping;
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
mod tests {
    use super::*;
    use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
    use serde_json::{Value, json};

    fn call(
        ws: &mut Workspace<MemoryDocumentFiles>,
        method: &str,
        args: &Value,
    ) -> Result<Value, String> {
        let request = args.to_string();
        let reply = try_dispatch(&mut ws.state, method, request.as_bytes()).unwrap();
        reply
            .map(|bytes| serde_json::from_slice(&bytes).unwrap())
            .map_err(|e| e.to_string())
    }

    #[test]
    fn planes_round_trip_and_an_empty_list_clears_them() {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let args = json!({
            "planes": [{"origin": [0, 0, 1], "normal": [0, 0, 2], "flipped": true}],
            "capVisible": true,
        });
        let set = call(&mut ws, METHOD_VIEW_SET_CLIPPING_PLANES, &args).unwrap();
        let get = call(&mut ws, METHOD_VIEW_GET_CLIPPING_PLANES, &json!({})).unwrap();
        assert_eq!(set, get);
        assert_eq!(get["planes"][0]["flipped"], true);
        assert_eq!(get["capVisible"], true);
        call(&mut ws, METHOD_VIEW_SET_CLIPPING_PLANES, &json!({})).unwrap();
        let (view, revision) = ws.live_clipping();
        assert_eq!((view.planes.is_none(), revision), (true, 2));
    }

    #[test]
    fn invalid_requests_are_refused_and_keep_the_active_planes() {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let good = json!({"origin": [0, 0, 0], "normal": [1, 0, 0]});
        let flat = json!({"origin": [0, 0, 0], "normal": [0, 0, 0]});
        call(
            &mut ws,
            METHOD_VIEW_SET_CLIPPING_PLANES,
            &json!({"planes": [good]}),
        )
        .unwrap();
        let seven = json!({"planes": vec![good.clone(); 7]});
        let error = call(&mut ws, METHOD_VIEW_SET_CLIPPING_PLANES, &seven).unwrap_err();
        assert!(error.contains("count 7"), "{error}");
        let error = call(
            &mut ws,
            METHOD_VIEW_SET_CLIPPING_PLANES,
            &json!({"planes": [good, flat]}),
        );
        assert!(error.unwrap_err().contains("planes[1]"));
        assert_eq!(ws.live_clipping().1, 1);
    }

    #[test]
    fn host_lists_both_methods() {
        let methods = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
        assert!(
            METHODS
                .iter()
                .all(|m| methods.iter().any(|known| known == m))
        );
    }
}
