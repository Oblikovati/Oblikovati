// SPDX-License-Identifier: GPL-2.0-only
//! The mini-toolbars in the view and the file dialogs: `miniToolbar.*` and `dialogs.*`
//! (#4217, #4423).

use super::panels::{PanelStore, Reply, named, remove, upsert};
use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{
    Error,
    types::{MINI_TOOLBAR_BUTTON, MINI_TOOLBAR_CHECKBOX, MINI_TOOLBAR_COMBO, MINI_TOOLBAR_SLIDER},
    wire::*,
};
use std::path::Path;

/// In-canvas mini-toolbar methods.
pub const MINI_TOOLBAR_METHODS: [&str; 4] = [
    METHOD_MINI_TOOLBAR_SET,
    METHOD_MINI_TOOLBAR_UPDATE,
    METHOD_MINI_TOOLBAR_REMOVE,
    METHOD_MINI_TOOLBAR_LIST,
];

/// The file dialog. The web dialogs are in the list of the refused methods.
pub const DIALOG_METHODS: [&str; 1] = [METHOD_DIALOGS_SHOW_FILE_DIALOG];

const BY_USER: &str = "mini-toolbar";

impl PanelStore {
    pub(super) fn change_surface(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<(), Error>> {
        Some(match method {
            METHOD_MINI_TOOLBAR_SET => self.set_mini_toolbar(request),
            METHOD_MINI_TOOLBAR_UPDATE => self.update_mini_toolbar(request),
            METHOD_MINI_TOOLBAR_REMOVE => decode(method, request).and_then(|args| {
                let args: RemoveMiniToolbarArgs = args;
                remove(&mut self.specs.mini_toolbars, method, &args.id)
            }),
            METHOD_DIALOGS_SHOW_FILE_DIALOG => self.show_file_dialog(request),
            _ => return None,
        })
    }

    pub(super) fn list_toolbars(&self) -> Reply {
        encode(&ListMiniToolbarsResult {
            toolbars: Some(self.specs.mini_toolbars.clone()),
        })
    }

    fn set_mini_toolbar(&mut self, request: &[u8]) -> Result<(), Error> {
        let method = METHOD_MINI_TOOLBAR_SET;
        let toolbar = decode::<SetMiniToolbarArgs>(method, request)?.toolbar;
        if toolbar.id.trim().is_empty() {
            return Err(Error(format!("{method}: id is required")));
        }
        for control in toolbar.controls.iter().flatten() {
            check_control(control)?;
        }
        upsert(&mut self.specs.mini_toolbars, toolbar);
        Ok(())
    }

    fn update_mini_toolbar(&mut self, request: &[u8]) -> Result<(), Error> {
        let method = METHOD_MINI_TOOLBAR_UPDATE;
        let args: UpdateMiniToolbarArgs = decode(method, request)?;
        let toolbar = named(&mut self.specs.mini_toolbars, method, &args.id)?;
        // A refused update must not change a part of the toolbar.
        let mut controls = toolbar.controls.clone().unwrap_or_default();
        for new in args.controls.unwrap_or_default() {
            let old = control_of(&mut controls, method, &new.id)?;
            old.value = new.value;
            old.checked = new.checked;
            old.number = new.number;
            old.selected = new.selected;
        }
        toolbar.controls = Some(controls);
        Ok(())
    }

    /// Keep the value that the person set, and tell it to the add-in.
    pub(super) fn change_toolbar_value(
        &mut self,
        toolbar: String,
        control: &str,
        value: &str,
    ) -> Result<(), Error> {
        let shown = named(&mut self.specs.mini_toolbars, BY_USER, &toolbar)?;
        let changed = control_of(shown.controls.get_or_insert_default(), BY_USER, control)?;
        set_control(changed, value)?;
        let event = toolbar_changed_event(toolbar, changed);
        self.tell(event);
        Ok(())
    }

    /// "ok" and "cancel" also close the toolbar.
    pub(super) fn commit_toolbar(&mut self, toolbar: String, gesture: &str) -> Result<(), Error> {
        named(&mut self.specs.mini_toolbars, BY_USER, &toolbar)?;
        if gesture != "apply" {
            remove(&mut self.specs.mini_toolbars, BY_USER, &toolbar)?;
        }
        self.tell(MiniToolbarCommittedEvent {
            type_: EVENT_MINI_TOOLBAR_COMMITTED.into(),
            toolbar,
            gesture: gesture.into(),
        });
        Ok(())
    }

    /// Follow the active tool. A toolbar that belongs to a command goes away with the tool.
    /// The answer is true when a tool ended.
    pub(crate) fn follow_tool(&mut self, tool: Option<&str>) -> bool {
        if self.tool.as_deref() == tool {
            return false;
        }
        let ended = std::mem::replace(&mut self.tool, tool.map(str::to_owned));
        let before = self.specs.mini_toolbars.len();
        if ended.is_some() {
            let toolbars = &mut self.specs.mini_toolbars;
            toolbars.retain(|toolbar| toolbar.command.is_empty());
        }
        if self.specs.mini_toolbars.len() != before {
            self.revision += 1;
        }
        ended.is_some()
    }

    fn show_file_dialog(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: ShowFileDialogArgs = decode(METHOD_DIALOGS_SHOW_FILE_DIALOG, request)?;
        check_file_dialog(&args)?;
        upsert(&mut self.specs.file_dialogs, args);
        Ok(())
    }

    pub(super) fn choose_files(&mut self, dialog: String, paths: Vec<String>) -> Result<(), Error> {
        remove(&mut self.specs.file_dialogs, "file dialog", &dialog)?;
        self.tell(FileDialogChosenEvent {
            type_: EVENT_FILE_DIALOG_CHOSEN.into(),
            id: dialog,
            cancelled: paths.is_empty(),
            paths: (!paths.is_empty()).then_some(paths),
        });
        Ok(())
    }
}

fn control_of<'a>(
    controls: &'a mut [MiniToolbarControlSpec],
    by: &str,
    id: &str,
) -> Result<&'a mut MiniToolbarControlSpec, Error> {
    let known: Vec<String> = controls.iter().map(|one| one.id.clone()).collect();
    controls
        .iter_mut()
        .find(|one| one.id == id)
        .ok_or_else(|| Error(format!("{by}: control {id:?}: expected one of {known:?}")))
}

fn toolbar_changed_event(
    toolbar: String,
    changed: &MiniToolbarControlSpec,
) -> MiniToolbarChangedEvent {
    MiniToolbarChangedEvent {
        type_: EVENT_MINI_TOOLBAR_CHANGED.into(),
        toolbar,
        control: changed.id.clone(),
        value: changed.value.clone(),
        checked: changed.checked,
        number: changed.number,
        selected: changed.selected,
    }
}

fn set_control(control: &mut MiniToolbarControlSpec, value: &str) -> Result<(), Error> {
    let refused = |expected: &str| {
        Error(format!(
            "{BY_USER}: control {:?}: value {value:?}: expected {expected}",
            control.id
        ))
    };
    match control.kind {
        MINI_TOOLBAR_BUTTON => {}
        MINI_TOOLBAR_CHECKBOX => control.checked = value == "true",
        MINI_TOOLBAR_SLIDER => control.number = value.parse().map_err(|_| refused("a number"))?,
        MINI_TOOLBAR_COMBO => {
            control.selected =
                combo_option_index(control, value).ok_or_else(|| refused("one of the options"))?
        }
        _ => value.clone_into(&mut control.value),
    }
    Ok(())
}

fn combo_option_index(control: &MiniToolbarControlSpec, value: &str) -> Option<i64> {
    let index = control
        .options
        .iter()
        .flatten()
        .position(|opt| opt == value)?;
    i64::try_from(index).ok()
}

fn check_control(control: &MiniToolbarControlSpec) -> Result<(), Error> {
    let expected = if control.id.trim().is_empty() {
        "an ID"
    } else if control.kind == MINI_TOOLBAR_SLIDER && control.min >= control.max {
        "a slider with min below max"
    } else if control.kind == MINI_TOOLBAR_COMBO && control.options.iter().flatten().count() == 0 {
        "a list with options"
    } else {
        return Ok(());
    };
    Err(Error(format!(
        "{METHOD_MINI_TOOLBAR_SET}: control {:?} with the label {:?}: expected {expected}",
        control.id, control.label
    )))
}

/// "*.stl" and "*.*" keep the files with an end; a different wildcard has no meaning here.
fn is_file_ending(pattern: &str) -> bool {
    let end = pattern.trim().strip_prefix('*');
    end.is_some_and(|end| end == ".*" || !end.contains(['*', '?']))
}

fn check_file_dialog(args: &ShowFileDialogArgs) -> Result<(), Error> {
    let method = METHOD_DIALOGS_SHOW_FILE_DIALOG;
    if args.id.trim().is_empty() {
        return Err(Error(format!("{method}: id is required")));
    }
    check_filter_index(method, &args.filter, args.filter_index)?;
    if !args.initial_dir.is_empty() && !Path::new(&args.initial_dir).is_absolute() {
        return Err(Error(format!(
            "{method}: initialDir {:?}: expected an absolute path",
            args.initial_dir
        )));
    }
    Ok(())
}

fn check_filter_index(method: &str, filter: &str, filter_index: i64) -> Result<(), Error> {
    let filters = count_filters(filter)?;
    if usize::try_from(filter_index)
        .ok()
        .is_none_or(|i| i >= filters.max(1))
    {
        return Err(Error(format!(
            "{method}: filterIndex {filter_index}: expected the index of one of {filters} filters"
        )));
    }
    Ok(())
}

/// The number of pairs of a name and its patterns. An empty filter has none.
fn count_filters(filter: &str) -> Result<usize, Error> {
    let method = METHOD_DIALOGS_SHOW_FILE_DIALOG;
    if filter.is_empty() {
        return Ok(0);
    }
    let parts = filter.split('|').count();
    if !parts.is_multiple_of(2) {
        return Err(Error(format!(
            "{method}: filter {filter:?}: expected pairs such as \"Meshes (*.stl)|*.stl\""
        )));
    }
    let mut patterns = filter.split('|').skip(1).step_by(2);
    match patterns.find(|row| !row.split(';').all(is_file_ending)) {
        Some(wrong) => Err(Error(format!(
            "{method}: filter pattern {wrong:?}: expected file name ends such as \"*.stl;*.obj\" or \"*.*\""
        ))),
        None => Ok(parts / 2),
    }
}
