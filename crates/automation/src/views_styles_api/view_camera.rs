// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `view.getCamera`, `view.setCamera`, `view.setOrientation`,
//! `view.getDisplayMode`, `view.setDisplayMode`, and `view.listDisplayModes`.

use super::views::{ViewsState, default_camera, resolve_doc_id};
use crate::{decode, encode};
use oblikovati_api::{
    Error,
    types::{
        ARBITRARY_VIEW_ORIENTATION, BACK_VIEW_ORIENTATION, BOTTOM_VIEW_ORIENTATION,
        CURRENT_VIEW_ORIENTATION, DEFAULT_VIEW_ORIENTATION, DisplayModeEnum,
        FLAT_BACKSIDE_PIVOT_LEFT_VIEW_ORIENTATION, FLAT_BACKSIDE_PIVOT_RIGHT_VIEW_ORIENTATION,
        FLAT_BACKSIDE_PIVOT180_VIEW_ORIENTATION, FLAT_BACKSIDE_VIEW_ORIENTATION,
        FLAT_PIVOT_LEFT_VIEW_ORIENTATION, FLAT_PIVOT_RIGHT_VIEW_ORIENTATION,
        FLAT_PIVOT180_VIEW_ORIENTATION, FRONT_VIEW_ORIENTATION, HIDDEN_EDGE_RENDERING,
        ILLUSTRATION_RENDERING, ISO_BOTTOM_LEFT_VIEW_ORIENTATION,
        ISO_BOTTOM_RIGHT_VIEW_ORIENTATION, ISO_TOP_LEFT_VIEW_ORIENTATION,
        ISO_TOP_RIGHT_VIEW_ORIENTATION, LEFT_VIEW_ORIENTATION, MONOCHROME_RENDERING,
        ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
        Point, ProjectionTypeEnum, REALISTIC_RENDERING, RIGHT_VIEW_ORIENTATION,
        SAVED_CAMERA_VIEW_ORIENTATION, SHADED_RENDERING, SHADED_WITH_EDGES_RENDERING,
        SHADED_WITH_HIDDEN_EDGES_RENDERING, TECHNICAL_ILLUSTRATION_RENDERING, TOP_VIEW_ORIENTATION,
        Vector, ViewOrientationTypeEnum, WATERCOLOR_RENDERING, WIREFRAME_NO_HIDDEN_EDGES,
        WIREFRAME_RENDERING, WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
    },
    wire::{
        CameraView, DisplayModeInfo, DisplayModeView, GetCameraArgs, ListDisplayModesResult,
        SetCameraArgs, SetDisplayModeArgs, SetOrientationArgs,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

const ALL_DISPLAY_MODES: [(DisplayModeEnum, &str); 11] = [
    (SHADED_RENDERING, "Shaded"),
    (SHADED_WITH_EDGES_RENDERING, "Shaded with Edges"),
    (
        SHADED_WITH_HIDDEN_EDGES_RENDERING,
        "Shaded with Hidden Edges",
    ),
    (WIREFRAME_RENDERING, "Wireframe"),
    (WIREFRAME_NO_HIDDEN_EDGES, "Wireframe with Visible Edges"),
    (
        WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
        "Wireframe with Hidden Edges",
    ),
    (HIDDEN_EDGE_RENDERING, "Hidden Edge"),
    (REALISTIC_RENDERING, "Realistic"),
    (ILLUSTRATION_RENDERING, "Illustration"),
    (TECHNICAL_ILLUSTRATION_RENDERING, "Technical Illustration"),
    (MONOCHROME_RENDERING, "Monochrome"),
];

fn display_mode_name(mode: DisplayModeEnum) -> Option<&'static str> {
    if mode == WATERCOLOR_RENDERING {
        return Some("Watercolor");
    }
    ALL_DISPLAY_MODES
        .iter()
        .find(|(m, _)| *m == mode)
        .map(|(_, name)| *name)
}

fn is_valid_projection(proj: ProjectionTypeEnum) -> bool {
    proj == ORTHOGRAPHIC_PROJECTION
        || proj == PERSPECTIVE_PROJECTION
        || proj == PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
}

fn validate_camera(args: &SetCameraArgs) -> Result<(), Error> {
    let vals = [
        args.eye.x,
        args.eye.y,
        args.eye.z,
        args.target.x,
        args.target.y,
        args.target.z,
        args.up.x,
        args.up.y,
        args.up.z,
        args.fov,
    ];
    if vals.iter().any(|v| !v.is_finite()) {
        return Err(Error("view.setCamera: non-finite camera component".into()));
    }
    if args.fov <= 0.0 || args.fov >= std::f64::consts::PI {
        return Err(Error(format!(
            "view.setCamera: fov {} out of range (expected 0 < fov < pi)",
            args.fov
        )));
    }
    let dx = args.target.x - args.eye.x;
    let dy = args.target.y - args.eye.y;
    let dz = args.target.z - args.eye.z;
    let dist_sq = dx * dx + dy * dy + dz * dz;
    const EPS_SQ: f64 = 1e-18;
    if dist_sq < EPS_SQ {
        return Err(Error("view.setCamera: eye and target coincide".into()));
    }
    let up_sq = args.up.x * args.up.x + args.up.y * args.up.y + args.up.z * args.up.z;
    if up_sq < EPS_SQ {
        return Err(Error("view.setCamera: up vector is zero".into()));
    }
    // Cross product of view direction and up must be non-zero.
    let cx = dy * args.up.z - dz * args.up.y;
    let cy = dz * args.up.x - dx * args.up.z;
    let cz = dx * args.up.y - dy * args.up.x;
    let cross_sq = cx * cx + cy * cy + cz * cz;
    if cross_sq <= 1e-18 * dist_sq * up_sq {
        return Err(Error(
            "view.setCamera: up vector is parallel to the view direction".into(),
        ));
    }
    if args.projection.0 != 0 && !is_valid_projection(args.projection) {
        return Err(Error(format!(
            "view.setCamera: unknown ProjectionTypeEnum {}",
            args.projection.0
        )));
    }
    Ok(())
}

fn orientation_frame(
    orientation: ViewOrientationTypeEnum,
    current: &CameraView,
) -> Option<CameraView> {
    let d = 10.0;
    let (eye, up) = match orientation {
        x if x == FRONT_VIEW_ORIENTATION => ((0.0, 0.0, d), (0.0, 1.0, 0.0)),
        x if x == BACK_VIEW_ORIENTATION => ((0.0, 0.0, -d), (0.0, 1.0, 0.0)),
        x if x == RIGHT_VIEW_ORIENTATION => ((d, 0.0, 0.0), (0.0, 1.0, 0.0)),
        x if x == LEFT_VIEW_ORIENTATION => ((-d, 0.0, 0.0), (0.0, 1.0, 0.0)),
        x if x == TOP_VIEW_ORIENTATION => ((0.0, d, 0.0), (0.0, 0.0, -1.0)),
        x if x == BOTTOM_VIEW_ORIENTATION => ((0.0, -d, 0.0), (0.0, 0.0, 1.0)),
        x if x == ISO_TOP_RIGHT_VIEW_ORIENTATION || x == DEFAULT_VIEW_ORIENTATION => {
            ((d, d, d), (0.0, 1.0, 0.0))
        }
        x if x == ISO_TOP_LEFT_VIEW_ORIENTATION => ((-d, d, d), (0.0, 1.0, 0.0)),
        x if x == ISO_BOTTOM_RIGHT_VIEW_ORIENTATION => ((d, -d, d), (0.0, 1.0, 0.0)),
        x if x == ISO_BOTTOM_LEFT_VIEW_ORIENTATION => ((-d, -d, d), (0.0, 1.0, 0.0)),
        x if x == CURRENT_VIEW_ORIENTATION
            || x == ARBITRARY_VIEW_ORIENTATION
            || x == SAVED_CAMERA_VIEW_ORIENTATION =>
        {
            return Some(current.clone());
        }
        x if x == FLAT_BACKSIDE_VIEW_ORIENTATION
            || x == FLAT_BACKSIDE_PIVOT180_VIEW_ORIENTATION
            || x == FLAT_BACKSIDE_PIVOT_LEFT_VIEW_ORIENTATION
            || x == FLAT_BACKSIDE_PIVOT_RIGHT_VIEW_ORIENTATION
            || x == FLAT_PIVOT180_VIEW_ORIENTATION
            || x == FLAT_PIVOT_LEFT_VIEW_ORIENTATION
            || x == FLAT_PIVOT_RIGHT_VIEW_ORIENTATION =>
        {
            ((0.0, 0.0, d), (0.0, 1.0, 0.0))
        }
        _ => return None,
    };
    Some(CameraView {
        eye: Point {
            x: eye.0,
            y: eye.1,
            z: eye.2,
        },
        target: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Vector {
            x: up.0,
            y: up.1,
            z: up.2,
        },
        fov: current.fov,
        projection: current.projection,
    })
}

impl ViewsState {
    pub(crate) fn get_camera<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: GetCameraArgs = if request.is_empty() || request == b"null" {
            GetCameraArgs::default()
        } else {
            decode(method, request)?
        };
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views(doc_id);
        let camera = dv
            .views
            .get(dv.active_index)
            .map(|v| v.camera.clone())
            .unwrap_or_else(default_camera);
        encode(&camera)
    }

    pub(crate) fn set_camera<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetCameraArgs = decode(method, request)?;
        validate_camera(&args)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views_mut(doc_id);
        let active = dv
            .views
            .get_mut(dv.active_index)
            .ok_or_else(|| Error(format!("{method}: no active view")))?;
        active.camera.eye = args.eye;
        active.camera.target = args.target;
        active.camera.up = args.up;
        active.camera.fov = args.fov;
        if args.projection.0 != 0 {
            active.camera.projection = args.projection;
        }
        encode(&active.camera)
    }

    pub(crate) fn set_orientation<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetOrientationArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views_mut(doc_id);
        let active = dv
            .views
            .get_mut(dv.active_index)
            .ok_or_else(|| Error(format!("{method}: no active view")))?;
        let next = orientation_frame(args.orientation, &active.camera).ok_or_else(|| {
            Error(format!(
                "view.setOrientation: {} is not a defined ViewOrientationTypeEnum",
                args.orientation.0
            ))
        })?;
        active.camera = next.clone();
        encode(&next)
    }

    pub(crate) fn get_display_mode(&self) -> Result<Vec<u8>, Error> {
        let name = display_mode_name(self.display_mode).unwrap_or("Shaded with Edges");
        encode(&DisplayModeView {
            mode: self.display_mode,
            name: name.to_string(),
        })
    }

    pub(crate) fn set_display_mode(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetDisplayModeArgs = decode(method, request)?;
        let name = display_mode_name(args.mode).ok_or_else(|| {
            Error(format!(
                "view.setDisplayMode: unknown DisplayModeEnum {}",
                args.mode.0
            ))
        })?;
        self.display_mode = args.mode;
        encode(&DisplayModeView {
            mode: args.mode,
            name: name.to_string(),
        })
    }

    pub(crate) fn list_display_modes(&self) -> Result<Vec<u8>, Error> {
        let mut modes: Vec<DisplayModeInfo> = ALL_DISPLAY_MODES
            .iter()
            .map(|(mode, name)| DisplayModeInfo {
                mode: *mode,
                name: (*name).to_string(),
                active: *mode == self.display_mode,
            })
            .collect();
        modes.push(DisplayModeInfo {
            mode: WATERCOLOR_RENDERING,
            name: "Watercolor".to_string(),
            active: self.display_mode == WATERCOLOR_RENDERING,
        });
        encode(&ListDisplayModesResult { modes: Some(modes) })
    }
}
