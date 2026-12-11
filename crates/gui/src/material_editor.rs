// SPDX-License-Identifier: GPL-2.0-only
//! Edit a document material's Identity, Appearance, and Physical properties.
use crate::appearance_editor::{AppearanceDraft, PreviewOptions};
use crate::application::model_browser::color_dialog::ColorDialog;
use crate::declarative::view_models::assets::GuiMaterialMetadata as MaterialMetadata;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiAppearanceChange, GuiAssetChoice, GuiCommandState, GuiShellAction, widget_abi};
use imgui::{Condition, Ui};
use oblikovati_api::types::{AnisotropicElastic, Mechanical, Thermal};
#[path = "material_editor/appearance.rs"]
mod appearance;
#[path = "material_editor/identity.rs"]
mod identity;
#[path = "material_editor/physical.rs"]
mod physical;

/// One committed edit to a document material and optionally its linked document appearance.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMaterialEdit {
    pub document: u64,
    pub id: String,
    pub name: String,
    pub density: f64,
    pub isotropy_class: String,
    pub mechanical: Mechanical,
    pub thermal: Thermal,
    pub anisotropic: AnisotropicElastic,
    pub metadata: MaterialMetadata,
    pub appearance_edit: Option<GuiAppearanceChange>,
}

#[derive(Default)]
pub(crate) struct MaterialEditor {
    dock: DockableState,
    target: Option<(u64, String)>,
    draft: Option<MaterialDraft>,
    identity: identity::IdentityState,
    physical: physical::PhysicalState,
    preview_options: PreviewOptions,
    color_dialog: ColorDialog,
    texture_open: bool,
    confirm_close: bool,
    close_after_apply: bool,
}
impl DockableWindow for MaterialEditor {}

pub(crate) fn active_part_asset_target(
    target: &Option<(u64, String)>,
    state: &GuiCommandState,
) -> Option<(u64, String)> {
    target.clone().filter(|(document, _)| {
        state.document == Some(*document) && state.authoring == crate::GuiAuthoringContext::Part
    })
}

pub(crate) fn part_asset_dock_visible(
    target: &Option<(u64, String)>,
    state: &GuiCommandState,
    home_in_front: bool,
) -> bool {
    !home_in_front && active_part_asset_target(target, state).is_some()
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MaterialDraft {
    pub(crate) name: String,
    pub(crate) appearance_id: String,
    pub(crate) density: f64,
    pub(crate) isotropy_class: String,
    pub(crate) mechanical: Mechanical,
    pub(crate) thermal: Thermal,
    pub(crate) anisotropic: AnisotropicElastic,
    pub(crate) metadata: MaterialMetadata,
    pub(crate) appearance: Option<AppearanceDraft>,
}

impl MaterialDraft {
    fn read(asset: &GuiAssetChoice, appearances: &[GuiAssetChoice]) -> Option<Self> {
        let data = asset.material_data.as_ref()?;
        let appearance = appearances
            .iter()
            .find(|item| item.id == data.appearance_id)
            .and_then(AppearanceDraft::read);
        Some(Self {
            name: asset.name.clone(),
            appearance_id: data.appearance_id.clone(),
            density: data.density,
            isotropy_class: normalize_isotropy(&data.isotropy_class).into(),
            mechanical: data.mechanical.clone(),
            thermal: data.thermal.clone(),
            anisotropic: data.anisotropic.clone(),
            metadata: data.metadata.clone(),
            appearance,
        })
    }

    fn edit(&self, document: u64, id: &str, original: &Self) -> GuiMaterialEdit {
        let appearance_edit = match (&self.appearance, &original.appearance) {
            (Some(draft), Some(orig)) if draft != orig && !self.appearance_id.is_empty() => {
                Some(draft.edit(&self.appearance_id, orig))
            }
            _ => None,
        };
        GuiMaterialEdit {
            document,
            id: id.into(),
            name: self.name.trim().into(),
            density: self.density,
            isotropy_class: self.isotropy_class.clone(),
            mechanical: self.mechanical.clone(),
            thermal: self.thermal.clone(),
            anisotropic: self.anisotropic.clone(),
            metadata: self.metadata.clone(),
            appearance_edit,
        }
    }
}

pub(crate) fn normalize_isotropy(value: &str) -> &'static str {
    match value {
        "orthotropic" => "orthotropic",
        "transversely-isotropic" => "transversely-isotropic",
        _ => "isotropic",
    }
}

impl MaterialEditor {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>("###material-editor", &self.dock)
    }

    pub(crate) fn open(&mut self, document: u64, id: String) {
        if self.target.as_ref() != Some(&(document, id.clone())) {
            self.draft = None;
            self.identity = Default::default();
            self.physical = Default::default();
            self.preview_options = Default::default();
            self.confirm_close = false;
            self.close_after_apply = false;
        }
        self.target = Some((document, id));
        self.dock.set_open(true);
    }

    pub(crate) fn sync_docking(&self, state: &GuiCommandState, home_in_front: bool) {
        self.dock
            .set_open(part_asset_dock_visible(&self.target, state, home_in_front));
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some((document, id)) = active_part_asset_target(&self.target, state) else {
            return;
        };
        let Some(browser) = state.browser.as_ref() else {
            self.close();
            return;
        };
        let Some(asset) = browser
            .materials
            .iter()
            .find(|asset| asset.id == id && asset.document)
        else {
            self.close();
            return;
        };
        let Some(original) = MaterialDraft::read(asset, &browser.appearances) else {
            return;
        };
        if self.close_after_apply && self.draft.as_ref() == Some(&original) {
            self.close();
            return;
        }
        let appearance_asset = browser
            .appearances
            .iter()
            .find(|item| item.id == original.appearance_id);
        self.show_editor(
            ui,
            asset,
            appearance_asset,
            &original,
            document,
            state.transaction_open,
            actions,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn show_editor(
        &mut self,
        ui: &Ui,
        asset: &GuiAssetChoice,
        appearance_asset: Option<&GuiAssetChoice>,
        original: &MaterialDraft,
        document: u64,
        read_only: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let draft = self.draft.get_or_insert_with(|| original.clone());
        let title = format!("Material Editor — {}###material-editor", original.name);
        let mut open = true;
        let mut exit = EditorExit::KeepOpen;
        let origin = [ui.io().display_size[0] * 0.31, 130.];
        widget_abi::window_geometry(ui, origin, [405., 560.], Condition::FirstUseEver);
        Self::dockable_window(ui, &title, &mut open).build(|| {
            if let Some(_tabs) = ui.tab_bar("##material-editor-tabs") {
                if let Some(_tab) = ui.tab_item("Identity") {
                    let body_height =
                        (ui.content_region_avail()[1] - ui.frame_height_with_spacing() - 6.)
                            .max(1.);
                    ui.child_window("##material-identity")
                        .size([0., body_height])
                        .build(|| identity::draw(ui, draft, &mut self.identity));
                }
                if let Some(_tab) = ui.tab_item("Appearance") {
                    let body_height =
                        (ui.content_region_avail()[1] - ui.frame_height_with_spacing() - 6.)
                            .max(1.);
                    appearance::draw(
                        ui,
                        body_height,
                        appearance_asset,
                        &mut draft.appearance,
                        &mut self.preview_options,
                        &mut self.color_dialog,
                        &mut self.texture_open,
                    );
                }
                if let Some(_tab) = ui.tab_item("Physical") {
                    let body_height =
                        (ui.content_region_avail()[1] - ui.frame_height_with_spacing() - 6.)
                            .max(1.);
                    physical::draw(ui, body_height, draft, &mut self.physical);
                }
            }
            let changed = draft != original;
            let editable = changed && !draft.name.trim().is_empty() && !read_only;
            exit = editor_buttons(ui, editable, changed);
            if self.confirm_close {
                exit = confirm_exit(ui, editable);
            }
        });
        if !open {
            if draft == original {
                exit = EditorExit::Discard;
            } else {
                self.confirm_close = true;
            }
        }
        match exit {
            EditorExit::Apply | EditorExit::SaveAndClose => {
                draft.name = draft.name.trim().into();
                actions.push(GuiShellAction::EditDocumentMaterial(Box::new(
                    draft.edit(document, &asset.id, original),
                )));
                self.close_after_apply = exit == EditorExit::SaveAndClose;
                self.confirm_close = false;
            }
            EditorExit::PromptClose => self.confirm_close = true,
            EditorExit::Discard => self.close(),
            EditorExit::CancelClose => self.confirm_close = false,
            EditorExit::KeepOpen => {}
        }
    }

    fn close(&mut self) {
        self.dock.set_open(false);
        self.target = None;
        self.draft = None;
        self.identity = Default::default();
        self.physical = Default::default();
        self.preview_options = Default::default();
        self.confirm_close = false;
        self.texture_open = false;
        self.close_after_apply = false;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EditorExit {
    KeepOpen,
    Apply,
    SaveAndClose,
    PromptClose,
    Discard,
    CancelClose,
}

fn editor_buttons(ui: &Ui, editable: bool, changed: bool) -> EditorExit {
    let disabled = ui.begin_disabled(!editable);
    let ok = ui.button("OK");
    drop(disabled);
    if ok {
        return EditorExit::SaveAndClose;
    }
    ui.same_line();
    if ui.button("Cancel") {
        return if changed {
            EditorExit::PromptClose
        } else {
            EditorExit::Discard
        };
    }
    ui.same_line();
    let disabled = ui.begin_disabled(!editable);
    let apply = ui.button("Apply");
    drop(disabled);
    if apply {
        return EditorExit::Apply;
    }
    EditorExit::KeepOpen
}

pub(crate) enum SavePromptChoice {
    KeepOpen,
    SaveAndClose,
    Discard,
    CancelClose,
}

pub(crate) fn confirm_asset_edits(ui: &Ui, editable: bool, noun: &str) -> SavePromptChoice {
    ui.open_popup("Save Edits");
    let Some(_dialog) = ui.begin_modal_popup("Save Edits") else {
        return SavePromptChoice::KeepOpen;
    };
    ui.text(format!("Save changes to this {noun}?"));
    let disabled = ui.begin_disabled(!editable);
    let yes = ui.button("Yes");
    drop(disabled);
    ui.same_line();
    let no = ui.button("No");
    ui.same_line();
    let cancel = ui.button("Cancel");
    let choice = match (yes, no, cancel) {
        (true, _, _) => SavePromptChoice::SaveAndClose,
        (_, true, _) => SavePromptChoice::Discard,
        (_, _, true) => SavePromptChoice::CancelClose,
        _ => return SavePromptChoice::KeepOpen,
    };
    ui.close_current_popup();
    choice
}

fn confirm_exit(ui: &Ui, editable: bool) -> EditorExit {
    match confirm_asset_edits(ui, editable, "material") {
        SavePromptChoice::KeepOpen => EditorExit::KeepOpen,
        SavePromptChoice::SaveAndClose => EditorExit::SaveAndClose,
        SavePromptChoice::Discard => EditorExit::Discard,
        SavePromptChoice::CancelClose => EditorExit::CancelClose,
    }
}
