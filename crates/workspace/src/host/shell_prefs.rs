// SPDX-License-Identifier: GPL-2.0-only
//! Application HUD, display options, option groups, themes, keymap, language, and font
//! wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use std::collections::BTreeMap;

const ALL_OPTION_GROUPS: [&str; 5] = [
    OPTION_GROUP_GENERAL,
    OPTION_GROUP_DISPLAY,
    OPTION_GROUP_SKETCH,
    OPTION_GROUP_PART,
    OPTION_GROUP_SAVE,
];

pub(super) const METHODS: &[&str] = &[
    METHOD_APPLICATION_GET_HUD_OPTIONS,
    METHOD_APPLICATION_SET_HUD_OPTIONS,
    METHOD_DISPLAY_GET_OPTIONS,
    METHOD_DISPLAY_SET_OPTIONS,
    METHOD_THEME_LIST,
    METHOD_THEME_ACTIVE,
    METHOD_OPTIONS_LIST_GROUPS,
    METHOD_OPTIONS_GET_GROUP,
    METHOD_OPTIONS_SET_GROUP,
    METHOD_KEYMAP_LIST,
    METHOD_KEYMAP_SET_CHORD,
    METHOD_KEYMAP_SET_ALIAS,
    METHOD_KEYMAP_RESET,
    METHOD_KEYMAP_RESET_ALL,
    METHOD_KEYMAP_EXPORT,
    METHOD_KEYMAP_IMPORT,
    METHOD_LANGUAGE_INFO,
    METHOD_FONTS_LIST,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method.starts_with("keymap.") {
        return try_keymap(ws, method, request);
    }
    if method.starts_with("options.") {
        return try_options(ws, method, request);
    }
    try_misc_prefs(ws, method, request)
}

fn try_misc_prefs(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_APPLICATION_GET_HUD_OPTIONS => encode_wire_reply(&ws.shell.hud_options),
        METHOD_APPLICATION_SET_HUD_OPTIONS => set_hud_options(ws, request),
        METHOD_DISPLAY_GET_OPTIONS => encode_wire_reply(&ws.shell.display_mode_options),
        METHOD_DISPLAY_SET_OPTIONS => set_display_mode_options(ws, request),
        METHOD_THEME_LIST => list_themes(ws),
        METHOD_THEME_ACTIVE => active_theme(ws),
        METHOD_LANGUAGE_INFO => encode_wire_reply(&LanguageInfoResult {
            locale: "en-US".into(),
        }),
        METHOD_FONTS_LIST => list_fonts(),
        _ => return None,
    })
}

fn set_hud_options(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: HeadsUpDisplayOptionsView =
        decode_wire_arguments(METHOD_APPLICATION_SET_HUD_OPTIONS, request)?;
    ws.shell.hud_options = args;
    encode_wire_reply(&ws.shell.hud_options)
}

fn set_display_mode_options(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DisplayModeOptionsView = decode_wire_arguments(METHOD_DISPLAY_SET_OPTIONS, request)?;
    ws.shell.display_mode_options = args;
    encode_wire_reply(&ws.shell.display_mode_options)
}

fn list_themes(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let active_id = ws.preferences().themes.active_id();
    let themes = ws
        .preferences()
        .themes
        .list()
        .into_iter()
        .map(|t| ThemeSummary {
            name: t.label.clone(),
            kind: if t.dark {
                "dark".into()
            } else {
                "light".into()
            },
            active: t.id == active_id,
        })
        .collect();
    encode_wire_reply(&ListThemesResult {
        themes: Some(themes),
    })
}

fn active_theme(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let (name, dark) = ws
        .preferences()
        .themes
        .active()
        .map(|t| (t.label.clone(), t.dark))
        .unwrap_or_else(|| ("Dark".into(), true));
    let mut colors = BTreeMap::new();
    colors.insert(
        "surface".into(),
        if dark {
            "#1E1F22".into()
        } else {
            "#F7F8FA".into()
        },
    );
    colors.insert(
        "text".into(),
        if dark {
            "#E6E8EC".into()
        } else {
            "#1A1D21".into()
        },
    );
    encode_wire_reply(&ThemeView {
        name,
        kind: if dark { "dark".into() } else { "light".into() },
        colors: Some(colors),
    })
}

fn list_fonts() -> Result<Vec<u8>, Error> {
    let faces = vec![FontFace {
        family: "Noto Sans".into(),
        style: "Regular".into(),
        source: "embedded".into(),
        path: String::new(),
    }];
    encode_wire_reply(&ListFontsResult { faces: Some(faces) })
}

fn try_options(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_OPTIONS_LIST_GROUPS => list_option_groups(),
        METHOD_OPTIONS_GET_GROUP => get_option_group(ws, request),
        METHOD_OPTIONS_SET_GROUP => set_option_group(ws, request),
        _ => return None,
    })
}

fn list_option_groups() -> Result<Vec<u8>, Error> {
    let groups = ALL_OPTION_GROUPS.iter().map(|g| (*g).into()).collect();
    encode_wire_reply(&ListOptionGroupsResult {
        groups: Some(groups),
    })
}

fn get_option_group(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetOptionGroupArgs = decode_wire_arguments(METHOD_OPTIONS_GET_GROUP, request)?;
    let mut view = OptionGroupView {
        group: args.group.clone(),
        ..Default::default()
    };
    match args.group.as_str() {
        OPTION_GROUP_GENERAL => view.general = Some(Box::new(ws.shell.general_options.clone())),
        OPTION_GROUP_DISPLAY => view.display = Some(Box::new(ws.shell.display_options.clone())),
        OPTION_GROUP_SKETCH => view.sketch = Some(Box::new(ws.shell.sketch_options.clone())),
        OPTION_GROUP_PART => view.part = Some(Box::new(ws.shell.part_options.clone())),
        OPTION_GROUP_SAVE => view.save = Some(Box::new(ws.shell.save_options.clone())),
        other => {
            return Err(Error(format!(
                "option group {other:?}: expected one of {ALL_OPTION_GROUPS:?}"
            )));
        }
    }
    encode_wire_reply(&view)
}

fn set_option_group(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let view: OptionGroupView = decode_wire_arguments(METHOD_OPTIONS_SET_GROUP, request)?;
    apply_option_group(ws, view)?;
    ok_reply()
}

fn apply_option_group(ws: &mut WorkspaceState, view: OptionGroupView) -> Result<(), Error> {
    match view.group.as_str() {
        OPTION_GROUP_GENERAL => ws.shell.general_options = require_group(view.general, "general")?,
        OPTION_GROUP_DISPLAY => ws.shell.display_options = require_group(view.display, "display")?,
        OPTION_GROUP_SKETCH => ws.shell.sketch_options = require_group(view.sketch, "sketch")?,
        OPTION_GROUP_PART => ws.shell.part_options = require_group(view.part, "part")?,
        OPTION_GROUP_SAVE => ws.shell.save_options = require_group(view.save, "save")?,
        other => {
            return Err(Error(format!(
                "option group {other:?}: expected one of {ALL_OPTION_GROUPS:?}"
            )));
        }
    }
    Ok(())
}

fn require_group<T>(payload: Option<Box<T>>, name: &str) -> Result<T, Error> {
    payload.map(|b| *b).ok_or_else(|| {
        Error(format!(
            "option group {name:?}: expected matching {name} payload"
        ))
    })
}

fn try_keymap(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_KEYMAP_LIST => encode_wire_reply(&ListBindingsResult {
            bindings: Some(ws.preferences().keymap.catalog()),
        }),
        METHOD_KEYMAP_EXPORT => encode_wire_reply(&ws.preferences().keymap.export()),
        METHOD_KEYMAP_SET_CHORD => keymap_set_chord(ws, request),
        METHOD_KEYMAP_SET_ALIAS => keymap_set_alias(ws, request),
        METHOD_KEYMAP_RESET => keymap_reset(ws, request),
        METHOD_KEYMAP_RESET_ALL => keymap_reset_all(ws),
        METHOD_KEYMAP_IMPORT => keymap_import(ws, request),
        _ => return None,
    })
}

fn keymap_set_chord(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetChordArgs = decode_wire_arguments(METHOD_KEYMAP_SET_CHORD, request)?;
    ws.preferences_mut()
        .keymap
        .set_chord(&args.action_id, &args.chord)
        .map_err(Error)?;
    ok_reply()
}

fn keymap_set_alias(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetAliasArgs = decode_wire_arguments(METHOD_KEYMAP_SET_ALIAS, request)?;
    ws.preferences_mut()
        .keymap
        .set_alias(&args.action_id, &args.alias)
        .map_err(Error)?;
    ok_reply()
}

fn keymap_reset(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ResetBindingArgs = decode_wire_arguments(METHOD_KEYMAP_RESET, request)?;
    ws.preferences_mut()
        .keymap
        .reset(&args.action_id)
        .map_err(Error)?;
    ok_reply()
}

fn keymap_reset_all(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    ws.preferences_mut().keymap.reset_all();
    ok_reply()
}

fn keymap_import(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: KeymapExport = decode_wire_arguments(METHOD_KEYMAP_IMPORT, request)?;
    ws.preferences_mut()
        .keymap
        .restore_saved(&args)
        .map_err(Error)?;
    ok_reply()
}
