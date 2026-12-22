// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for `environment.*`, `triad.*`,
//! `manipulators.*`, and `windows.*` (#4217).

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, types::WINDOW_NORMAL, wire::*};
use std::collections::BTreeMap;

/// Built-in environment presets in gallery order (matches Go `renderer.EnvironmentGallery`).
const ENVIRONMENT_PRESETS: [&str; 6] = ["None", "Sky", "Studio", "Outdoors", "Overcast", "Sunset"];

/// Environment / IBL skybox methods wired on `FileHost`.
pub const ENVIRONMENT_METHODS: [&str; 4] = [
    METHOD_ENVIRONMENT_GET,
    METHOD_ENVIRONMENT_SET,
    METHOD_ENVIRONMENT_LIST_PRESETS,
    METHOD_ENVIRONMENT_LOAD_IMAGE,
];

/// Interactive triad gizmo methods wired on `FileHost`.
pub const TRIAD_METHODS: [&str; 4] = [
    METHOD_TRIAD_SHOW,
    METHOD_TRIAD_UPDATE,
    METHOD_TRIAD_HIDE,
    METHOD_TRIAD_GET,
];

/// Direct-manipulation handle methods wired on `FileHost`.
pub const MANIPULATOR_METHODS: [&str; 2] = [METHOD_MANIPULATORS_SET, METHOD_MANIPULATORS_REMOVE];

/// Host window frame and document-tab methods wired on `FileHost`.
pub const WINDOW_METHODS: [&str; 4] = [
    METHOD_WINDOWS_LIST_FRAMES,
    METHOD_WINDOWS_LIST_TABS,
    METHOD_WINDOWS_ACTIVATE_TAB,
    METHOD_WINDOWS_CLOSE_TAB,
];

#[derive(Clone)]
struct EnvironmentState {
    preset: String,
    file_path: String,
    rotation: f64,
    intensity: f64,
    show_image: bool,
}

impl Default for EnvironmentState {
    fn default() -> Self {
        Self {
            preset: "Sky".into(),
            file_path: String::new(),
            rotation: 0.0,
            intensity: 1.0,
            show_image: true,
        }
    }
}

impl EnvironmentState {
    fn to_view(&self) -> EnvironmentView {
        EnvironmentView {
            preset: if self.file_path.is_empty() {
                self.preset.clone()
            } else {
                String::new()
            },
            file_path: self.file_path.clone(),
            rotation: self.rotation,
            intensity: self.intensity,
            show_image: self.show_image,
        }
    }
}

#[derive(Clone)]
struct ManipulatorGroup {
    handles: Vec<ManipulatorHandleSpec>,
    command: String,
}

/// Headless state for environment IBL, triad gizmo, manipulators, and window frames.
pub(crate) struct SceneGizmosState {
    environment: EnvironmentState,
    triad: TriadSpec,
    manipulators: BTreeMap<String, ManipulatorGroup>,
    frame: ViewFrameInfo,
}

impl Default for SceneGizmosState {
    fn default() -> Self {
        Self {
            environment: EnvironmentState::default(),
            triad: TriadSpec::default(),
            manipulators: BTreeMap::new(),
            frame: ViewFrameInfo {
                caption: "Oblikovati".into(),
                state: WINDOW_NORMAL,
                width: 1280,
                height: 720,
            },
        }
    }
}

impl SceneGizmosState {
    pub(crate) fn dispatch(
        &mut self,
        list_tabs: &dyn Fn() -> Result<Vec<ViewTabInfo>, Error>,
        activate_tab: &mut dyn FnMut(u64) -> Result<(), Error>,
        close_tab: &mut dyn FnMut(u64, bool) -> Result<(), Error>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_ENVIRONMENT_GET => Some(encode(&self.environment.to_view())),
            METHOD_ENVIRONMENT_SET => Some(self.set_environment(request)),
            METHOD_ENVIRONMENT_LIST_PRESETS => Some(self.list_environment_presets()),
            METHOD_ENVIRONMENT_LOAD_IMAGE => Some(self.load_environment_image(request)),
            METHOD_TRIAD_SHOW => Some(self.show_triad(request, true)),
            METHOD_TRIAD_UPDATE => Some(self.show_triad(request, false)),
            METHOD_TRIAD_HIDE => {
                self.triad.visible = false;
                Some(encode(&OKResult { ok: true }))
            }
            METHOD_TRIAD_GET => Some(encode(&self.triad)),
            METHOD_MANIPULATORS_SET => Some(self.set_manipulators(request)),
            METHOD_MANIPULATORS_REMOVE => Some(self.remove_manipulators(request)),
            METHOD_WINDOWS_LIST_FRAMES => Some(encode(&ListViewFramesResult {
                frames: Some(vec![self.frame.clone()]),
            })),
            METHOD_WINDOWS_LIST_TABS => {
                Some(list_tabs().and_then(|tabs| encode(&ListViewTabsResult { tabs: Some(tabs) })))
            }
            METHOD_WINDOWS_ACTIVATE_TAB => Some(
                decode::<ActivateViewTabArgs>(METHOD_WINDOWS_ACTIVATE_TAB, request)
                    .and_then(|args| activate_tab(args.document))
                    .and_then(|()| encode(&OKResult { ok: true })),
            ),
            METHOD_WINDOWS_CLOSE_TAB => Some(
                decode::<CloseViewTabArgs>(METHOD_WINDOWS_CLOSE_TAB, request)
                    .and_then(|args| close_tab(args.document, args.force))
                    .and_then(|()| encode(&OKResult { ok: true })),
            ),
            _ => None,
        }
    }

    fn set_environment(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetEnvironmentArgs = decode(METHOD_ENVIRONMENT_SET, request)?;
        if !ENVIRONMENT_PRESETS.contains(&args.preset.as_str()) {
            return Err(Error(format!(
                "environment.set: unknown environment preset {:?}",
                args.preset
            )));
        }
        self.environment = EnvironmentState {
            preset: args.preset,
            file_path: String::new(),
            rotation: args.rotation,
            intensity: args.intensity,
            show_image: args.show_image,
        };
        encode(&self.environment.to_view())
    }

    fn list_environment_presets(&self) -> Result<Vec<u8>, Error> {
        let presets: Vec<EnvironmentPresetInfo> = ENVIRONMENT_PRESETS
            .iter()
            .map(|name| EnvironmentPresetInfo {
                name: (*name).into(),
                active: self.environment.file_path.is_empty() && self.environment.preset == *name,
            })
            .collect();
        encode(&EnvironmentPresetListResult {
            presets: Some(presets),
        })
    }

    fn load_environment_image(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: LoadEnvironmentImageArgs = decode(METHOD_ENVIRONMENT_LOAD_IMAGE, request)?;
        if args.file_path.trim().is_empty() {
            return Err(Error(
                "environment.loadImage requires a non-empty filePath".into(),
            ));
        }
        self.environment.file_path = args.file_path;
        self.environment.show_image = true;
        if self.environment.intensity == 0.0 {
            self.environment.intensity = 1.0;
        }
        encode(&self.environment.to_view())
    }

    fn show_triad(&mut self, request: &[u8], force_visible: bool) -> Result<Vec<u8>, Error> {
        let method = if force_visible {
            METHOD_TRIAD_SHOW
        } else {
            METHOD_TRIAD_UPDATE
        };
        let mut args: ShowTriadArgs = decode(method, request)?;
        if force_visible {
            args.triad.visible = true;
        }
        self.triad = args.triad;
        encode(&OKResult { ok: true })
    }

    fn set_manipulators(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetManipulatorsArgs = decode(METHOD_MANIPULATORS_SET, request)?;
        if args.id.trim().is_empty() {
            return Err(Error("manipulators.set: id is required".into()));
        }
        let group = ManipulatorGroup {
            handles: args.handles.unwrap_or_default(),
            command: args.command,
        };
        let _ = (&group.handles, &group.command);
        self.manipulators.insert(args.id, group);
        encode(&OKResult { ok: true })
    }

    fn remove_manipulators(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RemoveManipulatorsArgs = decode(METHOD_MANIPULATORS_REMOVE, request)?;
        if self.manipulators.remove(&args.id).is_none() {
            return Err(Error(format!(
                "manipulators.remove: unknown manipulator group {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }
}
