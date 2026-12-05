// SPDX-License-Identifier: GPL-2.0-only
//! Live `DesktopOwner` helpers for `advanced-surfacing/integration.feature` BDD scenarios.

use crate::files::{MemoryDocumentFiles as HeadMemFiles, OwnerThreadGuids};
use oblikovati_api::client::Client;
use oblikovati_api::types::WORK_REF_XY_PLANE;
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs,
};
use oblikovati_automation::dispatch::{DispatchWakeup, QueuedCaller};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_session::files::FileWorkspace;

#[derive(Clone)]
pub(super) struct IntegrationWake;

impl DispatchWakeup for IntegrationWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type IntegrationDesktopOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    HeadMemFiles,
    OwnerThreadGuids,
    DesktopObservations,
    IntegrationWake,
>;

pub(super) fn new_desktop_owner() -> IntegrationDesktopOwner {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), HeadMemFiles::default());
    DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        IntegrationWake,
        DesktopDispatchOptions::default(),
    )
}

pub(super) fn owner_client_call<R: Send + 'static>(
    owner: &mut IntegrationDesktopOwner,
    call: impl FnOnce(Client<QueuedCaller<IntegrationWake>>) -> R + Send + 'static,
) -> R {
    let caller = owner.caller();
    let worker = std::thread::spawn(move || call(Client::new(caller)));
    while !worker.is_finished() {
        let _ = owner.poll(32);
        std::thread::yield_now();
    }
    worker.join().expect("owner client worker")
}

/// Add a horizontal dimensioned line sketch on `DesktopOwner`'s active part document,
/// returning `(sketch_index, driving_width_param_name)`.
pub(super) fn add_dimensioned_line_sketch_on_owner(
    owner: &mut IntegrationDesktopOwner,
    offset_expr: Option<String>,
    width_expr: String,
    initial_width_cm: f64,
) -> (i64, String) {
    owner_client_call(owner, move |client| {
        let sk = if let Some(offset) = offset_expr {
            let wp = client
                .work_planes()
                .create(&CreateWorkPlaneArgs {
                    kind: "plane-offset".into(),
                    refs: Some(vec![WORK_REF_XY_PLANE.into()]),
                    offset,
                    ..Default::default()
                })
                .expect("create offset work plane");
            client
                .sketch()
                .create(&CreateSketchArgs {
                    work_plane_index: Some(Box::new(wp.index)),
                    ..Default::default()
                })
                .expect("create sketch on offset work plane")
        } else {
            client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "XY".into(),
                    ..Default::default()
                })
                .expect("create XY sketch")
        };
        let line = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "line".into(),
                points: Some(vec![
                    Some(vec![0.0, 0.0]),
                    Some(vec![initial_width_cm, 0.0]),
                ]),
                ..Default::default()
            })
            .expect("add sketch line");
        let pts = line.point_i_ds.as_deref().expect("line point_i_ds");
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk.sketch_index,
                kind: "fix".into(),
                entities: Some(vec![pts[0]]),
                ..Default::default()
            })
            .expect("fix start point");
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk.sketch_index,
                kind: "horizontal".into(),
                entities: Some(vec![line.entity_id]),
                ..Default::default()
            })
            .expect("horizontal constraint");
        let dim = client
            .dimension()
            .add(&AddDimensionArgs {
                sketch_index: sk.sketch_index,
                kind: "distance".into(),
                entities: Some(vec![pts[0], pts[1]]),
                expression: width_expr,
                orientation: "horizontal".into(),
                ..Default::default()
            })
            .expect("add width dimension");
        (sk.sketch_index, dim.parameter)
    })
}
