// SPDX-License-Identifier: GPL-2.0-only
//! Command catalog, Command Bar REPL, UI search, and canonical `view.*` wire handlers.

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::{
    events::DomainEvent,
    workspace::Workspace,
    workspace_state::WorkspaceState,
    workspace_windows::{apply_camera_view, camera_view},
};
use oblikovati_api::{
    Error,
    types::{
        ARBITRARY_VIEW_ORIENTATION, BACK_VIEW_ORIENTATION, BOTTOM_VIEW_ORIENTATION,
        CURRENT_VIEW_ORIENTATION, DEFAULT_VIEW_ORIENTATION, DisplayModeEnum,
        FLAT_BACKSIDE_PIVOT_LEFT_VIEW_ORIENTATION, FLAT_BACKSIDE_PIVOT_RIGHT_VIEW_ORIENTATION,
        FLAT_BACKSIDE_PIVOT180_VIEW_ORIENTATION, FLAT_BACKSIDE_VIEW_ORIENTATION,
        FLAT_PIVOT_LEFT_VIEW_ORIENTATION, FLAT_PIVOT_RIGHT_VIEW_ORIENTATION,
        FLAT_PIVOT180_VIEW_ORIENTATION, FRONT_VIEW_ORIENTATION, ILLUSTRATION_RENDERING,
        ISO_BOTTOM_LEFT_VIEW_ORIENTATION, ISO_BOTTOM_RIGHT_VIEW_ORIENTATION,
        ISO_TOP_LEFT_VIEW_ORIENTATION, ISO_TOP_RIGHT_VIEW_ORIENTATION, LEFT_VIEW_ORIENTATION,
        MONOCHROME_RENDERING, NO_GROUND_SHADOW, ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION,
        PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION, Point, ProjectionTypeEnum, REALISTIC_RENDERING,
        RIGHT_VIEW_ORIENTATION, SAVED_CAMERA_VIEW_ORIENTATION, SHADED_RENDERING,
        SHADED_WITH_EDGES_RENDERING, SHADED_WITH_HIDDEN_EDGES_RENDERING,
        TECHNICAL_ILLUSTRATION_RENDERING, TOP_VIEW_ORIENTATION, Vector, ViewOrientationTypeEnum,
        WATERCOLOR_RENDERING, WIREFRAME_NO_HIDDEN_EDGES, WIREFRAME_RENDERING,
        WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
    },
    wire::*,
};
use oblikovati_command_core::CATALOG_WIRE_METHODS;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

// tol:numerical — minimum squared norm for non-degenerate camera look and up vectors.
const CAMERA_VECTOR_SQ_TOL: f64 = 1.0e-18;

/// The modes that the view can show.
const DISPLAY_MODES: [(DisplayModeEnum, &str); 7] = [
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
    (MONOCHROME_RENDERING, "Monochrome"),
];

/// The modes of the contract that need shading that the view does not have.
const REFUSED_DISPLAY_MODES: [(DisplayModeEnum, &str); 4] = [
    (REALISTIC_RENDERING, "Realistic"),
    (ILLUSTRATION_RENDERING, "Illustration"),
    (TECHNICAL_ILLUSTRATION_RENDERING, "Technical Illustration"),
    (WATERCOLOR_RENDERING, "Watercolor"),
];

pub(super) const METHODS: &[&str] = &[
    METHOD_COMMANDS_LIST,
    METHOD_COMMANDS_EXECUTE,
    METHOD_UI_SEARCH,
    METHOD_COMMAND_LINE_SUBMIT,
    METHOD_VIEW_GET_CAMERA,
    METHOD_VIEW_SET_CAMERA,
    METHOD_VIEW_SET_ORIENTATION,
    METHOD_VIEW_GET_DISPLAY_MODE,
    METHOD_VIEW_SET_DISPLAY_MODE,
    METHOD_VIEW_LIST_DISPLAY_MODES,
    METHOD_VIEW_GET_SHADOWS,
    METHOD_VIEW_SET_SHADOWS,
];

pub(super) fn try_dispatch_workspace<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method != METHOD_COMMAND_LINE_SUBMIT {
        return None;
    }
    Some(command_line_submit(ws, request))
}

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == METHOD_UI_SEARCH {
        return Some(ui_search(ws, request));
    }
    if CATALOG_WIRE_METHODS.contains(&method) {
        return Some(dispatch_catalog(ws, method, request));
    }
    try_view(ws, method, request)
}

fn dispatch_catalog(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_COMMANDS_LIST => encode_wire_reply(&ws.catalog().list()),
        METHOD_COMMANDS_EXECUTE => execute_command(ws, request),
        METHOD_COMMANDS_CREATE => super::addin_commands::create(ws, request),
        METHOD_COMMANDS_SET_STATE => super::addin_commands::set_state(ws, request),
        _ => Err(Error(format!("unsupported catalog method {method:?}"))),
    }
}

fn execute_command(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ExecuteCommandArgs = decode_wire_arguments(METHOD_COMMANDS_EXECUTE, request)?;
    ws.run_catalog_command(&args)?;
    ok_reply()
}

impl WorkspaceState {
    /// Check a command of the catalog and tell the subscribers about its start and its end.
    pub(crate) fn run_catalog_command(&mut self, args: &ExecuteCommandArgs) -> Result<(), Error> {
        self.events_mut().publish(DomainEvent::CommandStarted {
            command_id: args.id.clone(),
        });
        let outcome = self
            .catalog()
            .execute(args)
            .map(|_| ())
            .map_err(|cause| Error(format!("commands.execute: {cause}")));
        self.events_mut().publish(DomainEvent::CommandEnded {
            command_id: args.id.clone(),
            committed: outcome.is_ok(),
        });
        outcome
    }
}

fn ui_search(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SearchCommandsArgs = decode_wire_arguments(METHOD_UI_SEARCH, request)?;
    encode_wire_reply(&ws.catalog().search(&args))
}

pub(super) fn command_line_submit<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SubmitCommandLineArgs = decode_wire_arguments(METHOD_COMMAND_LINE_SUBMIT, request)?;
    let line = args.line;
    let reply = ws.submit_command_line(&line);
    encode_wire_reply(&reply)
}

fn try_view(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_VIEW_GET_CAMERA => view_get_camera(ws, request),
        METHOD_VIEW_SET_CAMERA => view_set_camera(ws, request),
        METHOD_VIEW_SET_ORIENTATION => view_set_orientation(ws, request),
        METHOD_VIEW_GET_DISPLAY_MODE => view_get_display_mode(ws),
        METHOD_VIEW_SET_DISPLAY_MODE => view_set_display_mode(ws, request),
        METHOD_VIEW_LIST_DISPLAY_MODES => view_list_display_modes(ws),
        METHOD_VIEW_GET_SHADOWS => encode_wire_reply(ws.shadows()),
        METHOD_VIEW_SET_SHADOWS => view_set_shadows(ws, request),
        _ => return None,
    })
}

fn view_get_camera(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetCameraArgs = decode_wire_arguments(METHOD_VIEW_GET_CAMERA, request)?;
    verify_view_document(ws, args.document, METHOD_VIEW_GET_CAMERA)?;
    encode_wire_reply(&camera_view_from(ws))
}

fn view_set_camera(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetCameraArgs = decode_wire_arguments(METHOD_VIEW_SET_CAMERA, request)?;
    validate_camera(&args)?;
    verify_view_document(ws, args.document, METHOD_VIEW_SET_CAMERA)?;
    apply_camera_view(
        ws,
        &CameraView {
            eye: args.eye,
            target: args.target,
            up: args.up,
            fov: args.fov,
            projection: if args.projection.0 != 0 {
                args.projection
            } else {
                ws.camera_projection()
            },
        },
    );
    encode_wire_reply(&camera_view_from(ws))
}

fn view_set_orientation(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetOrientationArgs = decode_wire_arguments(METHOD_VIEW_SET_ORIENTATION, request)?;
    verify_view_document(ws, args.document, METHOD_VIEW_SET_ORIENTATION)?;
    let current = camera_view_from(ws);
    let next = orientation_frame(args.orientation, &current).ok_or_else(|| {
        Error(format!(
            "view.setOrientation: {} is not a defined ViewOrientationTypeEnum",
            args.orientation.0
        ))
    })?;
    apply_camera_view(ws, &next);
    encode_wire_reply(&next)
}

fn view_get_display_mode(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let mode = ws.display_mode();
    let name = display_mode_name(mode).unwrap_or("Shaded with Edges");
    encode_wire_reply(&DisplayModeView {
        mode,
        name: name.to_owned(),
    })
}

fn view_set_display_mode(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetDisplayModeArgs = decode_wire_arguments(METHOD_VIEW_SET_DISPLAY_MODE, request)?;
    let name = display_mode_name(args.mode)
        .ok_or_else(|| refused_display_mode(METHOD_VIEW_SET_DISPLAY_MODE, args.mode))?;
    ws.set_display_mode(args.mode);
    encode_wire_reply(&DisplayModeView {
        mode: args.mode,
        name: name.to_owned(),
    })
}

fn refused_display_mode(method: &str, mode: DisplayModeEnum) -> Error {
    let known = REFUSED_DISPLAY_MODES.iter().find(|(one, _)| *one == mode);
    Error(known.map_or_else(
        || format!("{method}: unknown DisplayModeEnum {}", mode.0),
        |(_, name)| format!("{method}: {name:?} is not supported yet"),
    ))
}

/// Check the first look of a new window.
pub(super) fn check_new_window(
    method: &str,
    (mode, projection): (DisplayModeEnum, ProjectionTypeEnum),
) -> Result<(), Error> {
    if display_mode_name(mode).is_none() {
        return Err(refused_display_mode(method, mode));
    }
    if is_valid_projection(projection) {
        return Ok(());
    }
    let known = [
        ORTHOGRAPHIC_PROJECTION.0,
        PERSPECTIVE_PROJECTION.0,
        PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION.0,
    ];
    Err(Error(format!(
        "{method}: newWindowProjection {}: expected one of {known:?}",
        projection.0
    )))
}

fn view_list_display_modes(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let active_mode = ws.display_mode();
    let modes = DISPLAY_MODES
        .iter()
        .map(|&(mode, name)| DisplayModeInfo {
            mode,
            name: name.to_owned(),
            active: mode == active_mode,
        })
        .collect();
    encode_wire_reply(&ListDisplayModesResult { modes: Some(modes) })
}

/// The view has only the shadow of a face on another face, with a sharp border.
fn refuse_missing_shadows(shadows: &ShadowSettings) -> Result<(), Error> {
    let ground = shadows.ground_shadow;
    let missing = [
        ("groundShadow", ground.0 != 0 && ground != NO_GROUND_SHADOW),
        ("ambientShadows", shadows.ambient_shadows),
        ("softness", shadows.softness > 0.0),
    ];
    let Some((name, _)) = missing.into_iter().find(|(_, asked)| *asked) else {
        return Ok(());
    };
    Err(Error(format!(
        "view.setShadows: {name} is not supported yet: expected only objectShadows and density"
    )))
}

fn view_set_shadows(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let shadows: ShadowSettings = decode_wire_arguments(METHOD_VIEW_SET_SHADOWS, request)?;
    if !shadows.density.is_finite() || !(0.0..=1.0).contains(&shadows.density) {
        return Err(Error(format!(
            "view.setShadows density {}: expected finite value in [0.0, 1.0]",
            shadows.density
        )));
    }
    if !shadows.softness.is_finite() || !(0.0..=1.0).contains(&shadows.softness) {
        return Err(Error(format!(
            "view.setShadows softness {}: expected finite value in [0.0, 1.0]",
            shadows.softness
        )));
    }
    refuse_missing_shadows(&shadows)?;
    ws.set_shadows(shadows.clone());
    encode_wire_reply(&shadows)
}

fn verify_view_document(ws: &WorkspaceState, raw: u64, method: &str) -> Result<(), Error> {
    if raw == 0 {
        return Ok(());
    }
    let id = DocumentId::new(raw).map_err(|e| Error(format!("{method}: {e}")))?;
    ws.document(id)
        .ok_or_else(|| Error(format!("{method}: document {raw} is not open")))?;
    Ok(())
}

pub(super) fn camera_view_from(ws: &WorkspaceState) -> CameraView {
    camera_view(ws.camera(), ws.camera_projection())
}

fn display_mode_name(mode: DisplayModeEnum) -> Option<&'static str> {
    DISPLAY_MODES
        .iter()
        .find(|&&(m, _)| m == mode)
        .map(|&(_, name)| name)
}

fn is_valid_projection(proj: ProjectionTypeEnum) -> bool {
    proj == ORTHOGRAPHIC_PROJECTION
        || proj == PERSPECTIVE_PROJECTION
        || proj == PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
}

fn camera_scalars(args: &SetCameraArgs) -> [f64; 10] {
    [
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
    ]
}

fn validate_camera(args: &SetCameraArgs) -> Result<(), Error> {
    if camera_scalars(args).iter().any(|v| !v.is_finite()) {
        return Err(Error("view.setCamera: non-finite camera component".into()));
    }
    if args.fov <= 0.0 || args.fov >= std::f64::consts::PI {
        return Err(Error(format!(
            "view.setCamera: fov {} out of range (expected 0 < fov < pi)",
            args.fov
        )));
    }
    validate_camera_basis(args)?;
    if args.projection.0 != 0 && !is_valid_projection(args.projection) {
        return Err(Error(format!(
            "view.setCamera: unknown ProjectionTypeEnum {}",
            args.projection.0
        )));
    }
    Ok(())
}

fn cross_norm_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let cx = a[1] * b[2] - a[2] * b[1];
    let cy = a[2] * b[0] - a[0] * b[2];
    let cz = a[0] * b[1] - a[1] * b[0];
    cx * cx + cy * cy + cz * cz
}

fn validate_camera_basis(args: &SetCameraArgs) -> Result<(), Error> {
    let dir = [
        args.target.x - args.eye.x,
        args.target.y - args.eye.y,
        args.target.z - args.eye.z,
    ];
    let dist_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if dist_sq < CAMERA_VECTOR_SQ_TOL {
        return Err(Error("view.setCamera: eye and target coincide".into()));
    }
    let up = [args.up.x, args.up.y, args.up.z];
    let up_sq = up[0] * up[0] + up[1] * up[1] + up[2] * up[2];
    if up_sq < CAMERA_VECTOR_SQ_TOL {
        return Err(Error("view.setCamera: up vector is zero".into()));
    }
    if cross_norm_sq(dir, up) <= CAMERA_VECTOR_SQ_TOL * dist_sq * up_sq {
        return Err(Error(
            "view.setCamera: up vector is parallel to the view direction".into(),
        ));
    }
    Ok(())
}

fn orientation_frame(
    orientation: ViewOrientationTypeEnum,
    current: &CameraView,
) -> Option<CameraView> {
    if is_unchanged_orientation(orientation) {
        return Some(current.clone());
    }
    let (eye, up) = orientation_eye_up(orientation)?;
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

fn is_unchanged_orientation(x: ViewOrientationTypeEnum) -> bool {
    x == CURRENT_VIEW_ORIENTATION
        || x == ARBITRARY_VIEW_ORIENTATION
        || x == SAVED_CAMERA_VIEW_ORIENTATION
}

fn orientation_eye_up(
    orientation: ViewOrientationTypeEnum,
) -> Option<((f64, f64, f64), (f64, f64, f64))> {
    let d = 10.0;
    let y_up = (0.0, 1.0, 0.0);
    Some(match orientation {
        x if x == FRONT_VIEW_ORIENTATION || is_flat_orientation(x) => ((0.0, 0.0, d), y_up),
        x if x == BACK_VIEW_ORIENTATION => ((0.0, 0.0, -d), y_up),
        x if x == RIGHT_VIEW_ORIENTATION => ((d, 0.0, 0.0), y_up),
        x if x == LEFT_VIEW_ORIENTATION => ((-d, 0.0, 0.0), y_up),
        x if x == TOP_VIEW_ORIENTATION => ((0.0, d, 0.0), (0.0, 0.0, -1.0)),
        x if x == BOTTOM_VIEW_ORIENTATION => ((0.0, -d, 0.0), (0.0, 0.0, 1.0)),
        x if x == ISO_TOP_RIGHT_VIEW_ORIENTATION || x == DEFAULT_VIEW_ORIENTATION => {
            ((d, d, d), y_up)
        }
        x if x == ISO_TOP_LEFT_VIEW_ORIENTATION => ((-d, d, d), y_up),
        x if x == ISO_BOTTOM_RIGHT_VIEW_ORIENTATION => ((d, -d, d), y_up),
        x if x == ISO_BOTTOM_LEFT_VIEW_ORIENTATION => ((-d, -d, d), y_up),
        _ => return None,
    })
}

fn is_flat_orientation(x: ViewOrientationTypeEnum) -> bool {
    x == FLAT_BACKSIDE_VIEW_ORIENTATION
        || x == FLAT_BACKSIDE_PIVOT180_VIEW_ORIENTATION
        || x == FLAT_BACKSIDE_PIVOT_LEFT_VIEW_ORIENTATION
        || x == FLAT_BACKSIDE_PIVOT_RIGHT_VIEW_ORIENTATION
        || x == FLAT_PIVOT180_VIEW_ORIENTATION
        || x == FLAT_PIVOT_LEFT_VIEW_ORIENTATION
        || x == FLAT_PIVOT_RIGHT_VIEW_ORIENTATION
}
