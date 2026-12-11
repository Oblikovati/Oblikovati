// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for `options.*` across all 5 groups
//! (`general`, `display`, `sketch`, `part`, `save`), delegating to injected
//! desktop preference owners when configured (#4217).

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, types::STARTUP_NEW_PART, wire::*};

const ALL_OPTION_GROUPS: [&str; 5] = [
    OPTION_GROUP_GENERAL,
    OPTION_GROUP_DISPLAY,
    OPTION_GROUP_SKETCH,
    OPTION_GROUP_PART,
    OPTION_GROUP_SAVE,
];

/// Headless fallback state for application option groups.
pub(crate) struct HeadlessOptionsState {
    general: GeneralOptionsView,
    display: DisplayOptionsView,
    sketch: SketchOptionsView,
    part: PartOptionsView,
    save: SaveOptionsView,
}

impl Default for HeadlessOptionsState {
    fn default() -> Self {
        Self {
            general: GeneralOptionsView {
                startup_action: STARTUP_NEW_PART,
            },
            display: DisplayOptionsView {
                color_scheme: "Dark".into(),
                view_cube_hidden: false,
                compass_hidden: false,
                lock_to_selection: false,
                cube_inactive_opacity: 0.5,
                cube_size_px: 120,
                cube_corner: 0,
            },
            sketch: SketchOptionsView {
                grid_spacing_cm: 1.0,
                grid_visible: true,
                grid_major_every: 5,
                snap_to_points: true,
                snap_to_grid: false,
                auto_project_origin: true,
            },
            part: PartOptionsView {
                chamfer_flat_corners: false,
                look_at_sketch_plane: Some(Box::new(true)),
                startup_sketch_plane: None,
            },
            save: SaveOptionsView {
                thumbnail: Default::default(),
                save_dependents: true,
                old_versions_to_keep: 1,
            },
        }
    }
}

impl HeadlessOptionsState {
    /// Dispatch `options.*` when not owned by an injected desktop preference store.
    pub(crate) fn dispatch(
        &mut self,
        has_injected_sketch: bool,
        has_injected_part: bool,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_OPTIONS_LIST_GROUPS => {
                if has_injected_sketch || has_injected_part {
                    return None;
                }
                Some(encode(&ListOptionGroupsResult {
                    groups: Some(
                        ALL_OPTION_GROUPS
                            .iter()
                            .map(|group| (*group).into())
                            .collect(),
                    ),
                }))
            }
            METHOD_OPTIONS_GET_GROUP => {
                let args: GetOptionGroupArgs = match decode(method, request) {
                    Ok(args) => args,
                    Err(err) => return Some(Err(err)),
                };
                if (args.group == OPTION_GROUP_SKETCH && has_injected_sketch)
                    || (args.group == OPTION_GROUP_PART && has_injected_part)
                {
                    return None;
                }
                Some(self.get_group(&args.group))
            }
            METHOD_OPTIONS_SET_GROUP => {
                let view: OptionGroupView = match decode(method, request) {
                    Ok(view) => view,
                    Err(err) => return Some(Err(err)),
                };
                if (view.group == OPTION_GROUP_SKETCH && has_injected_sketch)
                    || (view.group == OPTION_GROUP_PART && has_injected_part)
                {
                    return None;
                }
                Some(self.set_group(view))
            }
            _ => None,
        }
    }

    fn get_group(&self, group: &str) -> Result<Vec<u8>, Error> {
        let mut view = OptionGroupView {
            group: group.into(),
            ..Default::default()
        };
        match group {
            OPTION_GROUP_GENERAL => view.general = Some(Box::new(self.general.clone())),
            OPTION_GROUP_DISPLAY => view.display = Some(Box::new(self.display.clone())),
            OPTION_GROUP_SKETCH => view.sketch = Some(Box::new(self.sketch.clone())),
            OPTION_GROUP_PART => view.part = Some(Box::new(self.part.clone())),
            OPTION_GROUP_SAVE => view.save = Some(Box::new(self.save.clone())),
            _ => {
                return Err(Error(format!(
                    "options.getGroup: unknown option group {group:?} (one of general/display/sketch/part/save)"
                )));
            }
        }
        encode(&view)
    }

    fn set_group(&mut self, view: OptionGroupView) -> Result<Vec<u8>, Error> {
        match view.group.as_str() {
            OPTION_GROUP_GENERAL => {
                let Some(payload) = view.general else {
                    return Err(Error(
                        "options.setGroup: group \"general\" requires general payload".into(),
                    ));
                };
                self.general = *payload;
            }
            OPTION_GROUP_DISPLAY => {
                let Some(payload) = view.display else {
                    return Err(Error(
                        "options.setGroup: group \"display\" requires display payload".into(),
                    ));
                };
                self.display = *payload;
            }
            OPTION_GROUP_SKETCH => {
                let Some(payload) = view.sketch else {
                    return Err(Error(
                        "options.setGroup: group \"sketch\" requires sketch payload".into(),
                    ));
                };
                self.sketch = *payload;
            }
            OPTION_GROUP_PART => {
                let Some(payload) = view.part else {
                    return Err(Error(
                        "options.setGroup: group \"part\" requires part payload".into(),
                    ));
                };
                self.part = *payload;
            }
            OPTION_GROUP_SAVE => {
                let Some(payload) = view.save else {
                    return Err(Error(
                        "options.setGroup: group \"save\" requires save payload".into(),
                    ));
                };
                self.save = *payload;
            }
            other => {
                return Err(Error(format!(
                    "options.setGroup: unknown option group {other:?}"
                )));
            }
        }
        encode(&OKResult { ok: true })
    }
}
