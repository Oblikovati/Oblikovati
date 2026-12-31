// SPDX-License-Identifier: GPL-2.0-only
//! The model states and the design views of a part (#4308).

use super::WireRequest;
use crate::runtime::{
    DesktopRuntime,
    scene_upload::{build_viewport_camera, camera_state_from_viewport},
};
use oblikovati_api::{
    types::{
        ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PartDesignViewCamera, Point, Vector,
        ViewOrientationTypeEnum,
    },
    wire::*,
};
use oblikovati_gui::{GuiBrowserChoice, GuiPartViewOption};
use oblikovati_viewport::ViewportCamera;
use oblikovati_workspace::{CameraState, DocumentFiles};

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

    /// Record body visibility in the active unlocked part design view (#4429).
    pub(super) fn record_body_visibility_in_active_view(
        &mut self,
        key: &str,
        visible: bool,
    ) -> Result<(), String> {
        let Some((id, locked)) = self.active_part_design_view()? else {
            return Ok(());
        };
        if locked {
            return Ok(());
        }
        let args = SetPartDesignViewBodyVisibilityArgs {
            id,
            body_keys: Some(vec![key.to_owned()]),
            visible,
        };
        let req = WireRequest::new(METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY, &args)?;
        self.request_reply(&req).map(|_| ())
    }

    fn active_part_design_view(&mut self) -> Result<Option<(u64, bool)>, String> {
        if !self.is_active_part() {
            return Ok(None);
        }
        let method = METHOD_PART_DESIGN_VIEWS_LIST;
        let reply = self.request_reply(&WireRequest::without_arguments(method))?;
        let reply: PartDesignViewsResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        let active = reply
            .views
            .unwrap_or_default()
            .into_iter()
            .find(|v| v.active);
        Ok(active.map(|view| (view.id, view.locked)))
    }

    /// An active view shows the model from its saved camera, or from its standard side.
    fn show_design_view(&mut self, id: u64) -> Result<(), String> {
        let method = METHOD_PART_DESIGN_VIEWS_ACTIVATE;
        let reply = self.request_reply(&WireRequest::new(method, &PartDesignViewRef { id })?)?;
        let reply: PartDesignViewResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        self.sync_design_view_bodies(reply.view.hidden_body_keys.as_deref().unwrap_or(&[]))?;
        self.sync_display_from_workspace()?;
        self.apply_design_view_camera(reply.view.camera, reply.view.standard_orientation)
    }

    fn sync_design_view_bodies(&mut self, hidden: &[String]) -> Result<(), String> {
        for body in self.active_body_rows()? {
            let visible = !hidden.iter().any(|k| k.eq_ignore_ascii_case(&body.key));
            if body.visible != visible {
                let args = BodySetVisibleArgs {
                    body_index: body.index,
                    visible,
                };
                self.request_reply(&WireRequest::new(METHOD_BODY_SET_VISIBLE, &args)?)?;
            }
        }
        Ok(())
    }

    fn apply_design_view_camera(
        &mut self,
        camera: Option<Box<PartDesignViewCamera>>,
        orientation: ViewOrientationTypeEnum,
    ) -> Result<(), String> {
        if let Some(camera) = camera {
            self.remember_view();
            self.show_saved_camera(&camera);
            return Ok(());
        }
        if orientation != ViewOrientationTypeEnum::default() {
            self.apply_standard_orientation(orientation)?;
        }
        Ok(())
    }

    fn apply_standard_orientation(
        &mut self,
        orientation: ViewOrientationTypeEnum,
    ) -> Result<(), String> {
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
        let optics = self.workspace.camera().optics;
        let shown = camera_state_from_viewport(&ViewportCamera {
            eye: [camera.eye.x, camera.eye.y, camera.eye.z],
            target: [camera.target.x, camera.target.y, camera.target.z],
            up: [camera.up.x, camera.up.y, camera.up.z],
            scale: camera.scale,
            near: camera.near,
            far: camera.far,
            perspective: camera.projection != ORTHOGRAPHIC_PROJECTION,
            ..ViewportCamera::default()
        });
        self.show_view(CameraState { optics, ..shown });
    }

    /// The design view has the height of the view without the scales of the window.
    fn save_design_view_camera(&mut self, id: u64) -> Result<(), String> {
        let camera = saved_camera(&build_viewport_camera(self.workspace.camera()));
        let args = CapturePartDesignViewCameraArgs { id, camera };
        self.run_request(&WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA,
            &args,
        )?)
    }
}

fn point_from(c: [f64; 3]) -> Point {
    Point {
        x: c[0],
        y: c[1],
        z: c[2],
    }
}

fn vector_from(c: [f64; 3]) -> Vector {
    Vector {
        x: c[0],
        y: c[1],
        z: c[2],
    }
}

fn saved_camera(camera: &ViewportCamera) -> PartDesignViewCamera {
    let projection = if camera.perspective {
        PERSPECTIVE_PROJECTION
    } else {
        ORTHOGRAPHIC_PROJECTION
    };
    PartDesignViewCamera {
        eye: point_from(camera.eye),
        target: point_from(camera.target),
        up: vector_from(camera.up),
        scale: camera.scale,
        near: camera.near,
        far: camera.far,
        projection,
    }
}

fn design_view_request(choice: &GuiBrowserChoice) -> Option<Result<WireRequest, String>> {
    use GuiBrowserChoice as C;
    Some(match choice {
        C::CopyPartView(source_id) => copy_view_req(*source_id),
        C::RenamePartView { id, name } => rename_view_req(*id, name),
        C::LockPartView { id, locked } => lock_view_req(*id, *locked),
        C::SetPartViewOption { id, option } => view_option_req(*id, option),
        _ => return None,
    })
}

fn copy_view_req(source_id: u64) -> Result<WireRequest, String> {
    WireRequest::new(
        METHOD_PART_DESIGN_VIEWS_COPY,
        &CopyPartDesignViewArgs {
            source_id,
            ..Default::default()
        },
    )
}

fn rename_view_req(id: u64, name: &str) -> Result<WireRequest, String> {
    WireRequest::new(
        METHOD_PART_DESIGN_VIEWS_RENAME,
        &RenamePartDesignViewArgs {
            id,
            name: name.to_owned(),
        },
    )
}

fn lock_view_req(id: u64, locked: bool) -> Result<WireRequest, String> {
    let args = SetPartDesignViewOptionsArgs {
        id,
        locked: Some(Box::new(locked)),
        ..Default::default()
    };
    WireRequest::new(METHOD_PART_DESIGN_VIEWS_SET_OPTIONS, &args)
}

fn view_option_req(id: u64, option: &GuiPartViewOption) -> Result<WireRequest, String> {
    use GuiPartViewOption as O;
    let mut args = SetPartDesignViewOptionsArgs {
        id,
        ..Default::default()
    };
    match *option {
        O::Published(on) => args.published = Some(Box::new(on)),
        O::AutosaveCamera(on) => args.autosave_camera = Some(Box::new(on)),
        O::AnnotationScale(scale) => args.annotation_scale = Some(Box::new(scale.into())),
    }
    WireRequest::new(METHOD_PART_DESIGN_VIEWS_SET_OPTIONS, &args)
}

pub(super) fn model_state_request(
    choice: &GuiBrowserChoice,
) -> Option<Result<WireRequest, String>> {
    use GuiBrowserChoice as C;
    let state_args = |id, name| ModelStateNameArgs { id, name };
    Some(match choice {
        C::CopyModelState(id) => {
            WireRequest::new(METHOD_MODEL_STATES_COPY, &state_args(*id, String::new()))
        }
        C::RenameModelState { id, name } => {
            WireRequest::new(METHOD_MODEL_STATES_RENAME, &state_args(*id, name.clone()))
        }
        C::ActivateModelState(id) => {
            WireRequest::new(METHOD_MODEL_STATES_ACTIVATE, &RepRef { id: *id })
        }
        _ => return None,
    })
}
