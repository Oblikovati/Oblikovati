// SPDX-License-Identifier: GPL-2.0-only
//! The model states and the design views of a part (#4308).

use super::WireRequest;
use crate::runtime::{DesktopRuntime, scene_upload::camera_state_from_viewport};
use oblikovati_api::{
    types::{
        ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PartDesignViewCamera, Point, Vector,
        ViewOrientationTypeEnum,
    },
    wire::*,
};
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_viewport::ViewportCamera;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `None` when the choice is not about a design view.
    pub(super) fn run_design_view_choice(
        &mut self,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        Some(match choice {
            GuiBrowserChoice::ActivatePartView(id) => self.show_design_view(*id),
            GuiBrowserChoice::SavePartViewCamera(id) => self.save_design_view_camera(*id),
            other => design_view_request(other)?.and_then(|request| self.run_request(&request)),
        })
    }

    pub(super) fn activate_ipart_member(&mut self, member: u64) -> Result<(), String> {
        let part = self.workspace.active_document_id();
        let part = part.ok_or_else(|| format!("iPart member {member}: expected an open part"))?;
        let changed = self
            .workspace
            .edit_part(part, "Activate iPart Member", |part| {
                part.activate_ipart_member(member)
            });
        changed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(|_| ())
    }

    /// An active view shows the model from its saved camera, or from its standard side.
    fn show_design_view(&mut self, id: u64) -> Result<(), String> {
        let method = METHOD_PART_DESIGN_VIEWS_ACTIVATE;
        let request = WireRequest::new(method, &PartDesignViewRef { id })?;
        let reply = self.request_reply(&request)?;
        let reply: PartDesignViewResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        self.sync_display_from_workspace()?;
        if let Some(camera) = reply.view.camera {
            self.remember_view();
            self.show_saved_camera(&camera);
            return Ok(());
        }
        let orientation = reply.view.standard_orientation;
        if orientation == ViewOrientationTypeEnum::default() {
            return Ok(());
        }
        self.remember_view();
        let args = SetOrientationArgs {
            orientation,
            ..Default::default()
        };
        self.run_request(&WireRequest::new(METHOD_VIEW_SET_ORIENTATION, &args)?)?;
        self.sync_camera_from_workspace();
        Ok(())
    }

    fn show_saved_camera(&mut self, camera: &PartDesignViewCamera) {
        self.workspace.set_camera_projection(camera.projection);
        self.show_view(camera_state_from_viewport(&ViewportCamera {
            eye: [camera.eye.x, camera.eye.y, camera.eye.z],
            target: [camera.target.x, camera.target.y, camera.target.z],
            up: [camera.up.x, camera.up.y, camera.up.z],
            scale: camera.scale,
            near: camera.near,
            far: camera.far,
            perspective: camera.projection != ORTHOGRAPHIC_PROJECTION,
        }));
    }

    fn save_design_view_camera(&mut self, id: u64) -> Result<(), String> {
        let camera = saved_camera(&self.current_camera);
        let args = CapturePartDesignViewCameraArgs { id, camera };
        self.run_request(&WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA,
            &args,
        )?)
    }
}

fn saved_camera(camera: &ViewportCamera) -> PartDesignViewCamera {
    let ([ex, ey, ez], [tx, ty, tz], [ux, uy, uz]) = (camera.eye, camera.target, camera.up);
    PartDesignViewCamera {
        eye: Point {
            x: ex,
            y: ey,
            z: ez,
        },
        target: Point {
            x: tx,
            y: ty,
            z: tz,
        },
        up: Vector {
            x: ux,
            y: uy,
            z: uz,
        },
        scale: camera.scale,
        near: camera.near,
        far: camera.far,
        projection: if camera.perspective {
            PERSPECTIVE_PROJECTION
        } else {
            ORTHOGRAPHIC_PROJECTION
        },
    }
}

fn design_view_request(choice: &GuiBrowserChoice) -> Option<Result<WireRequest, String>> {
    Some(match choice {
        GuiBrowserChoice::CopyPartView(source_id) => WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_COPY,
            &CopyPartDesignViewArgs {
                source_id: *source_id,
                ..Default::default()
            },
        ),
        GuiBrowserChoice::RenamePartView { id, name } => WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_RENAME,
            &RenamePartDesignViewArgs {
                id: *id,
                name: name.clone(),
            },
        ),
        GuiBrowserChoice::LockPartView { id, locked } => WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_SET_OPTIONS,
            &SetPartDesignViewOptionsArgs {
                id: *id,
                locked: Some(Box::new(*locked)),
                ..Default::default()
            },
        ),
        _ => return None,
    })
}

pub(super) fn model_state_request(
    choice: &GuiBrowserChoice,
) -> Option<Result<WireRequest, String>> {
    Some(match choice {
        GuiBrowserChoice::CopyModelState(id) => WireRequest::new(
            METHOD_MODEL_STATES_COPY,
            &ModelStateNameArgs {
                id: *id,
                ..Default::default()
            },
        ),
        GuiBrowserChoice::RenameModelState { id, name } => WireRequest::new(
            METHOD_MODEL_STATES_RENAME,
            &ModelStateNameArgs {
                id: *id,
                name: name.clone(),
            },
        ),
        GuiBrowserChoice::ActivateModelState(id) => {
            WireRequest::new(METHOD_MODEL_STATES_ACTIVATE, &RepRef { id: *id })
        }
        _ => return None,
    })
}
