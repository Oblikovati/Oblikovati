// SPDX-License-Identifier: GPL-2.0-only
//! The Material Editor window: Identity, Appearance, and Physical tabs with live draft tracking.

use super::{material_editor_tabs, question::SaveQuestion, types::GuiSaveAnswer};
use crate::GuiAccessibleRole as Role;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{DockableWindow, retitled};
use crate::widget_abi::button;
use imgui::Ui;
use std::collections::HashMap;

pub(super) const WINDOW: &str = "Material Editor";
const POSITION: [f32; 2] = [410., 130.];
const SIZE: [f32; 2] = [460., 680.];

pub(super) const MATERIAL_TYPES: [&str; 14] = [
    "Plastic",
    "Metal",
    "Wood",
    "Glass",
    "Ceramic",
    "Stone",
    "Liquid",
    "Gas",
    "Masonry",
    "Textile",
    "Paint/Coating",
    "Earth",
    "Generic",
    "Concrete",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum MaterialTab {
    #[default]
    Identity,
    Appearance,
    Physical,
}

impl MaterialTab {
    pub(super) const ALL: [Self; 3] = [Self::Identity, Self::Appearance, Self::Physical];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Identity => "Identity",
            Self::Appearance => "Appearance",
            Self::Physical => "Physical",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PhysicalBehavior {
    #[default]
    Isotropic,
    Orthotropic,
    TransverseIsotropic,
}

impl PhysicalBehavior {
    pub(super) const ALL: [Self; 3] = [
        Self::Isotropic,
        Self::Orthotropic,
        Self::TransverseIsotropic,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Isotropic => "Isotropic",
            Self::Orthotropic => "Orthotropic",
            Self::TransverseIsotropic => "Transverse Isotropic",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MaterialDraft {
    pub(super) name: String,
    pub(super) description: String,
    pub(super) material_type: String,
    pub(super) comments: String,
    pub(super) keywords: String,
    pub(super) manufacturer: String,
    pub(super) model: String,
    pub(super) cost: String,
    pub(super) url: String,
    pub(super) keynote: String,
    pub(super) mark: String,
    pub(super) appearance: AppearanceDraft,
    pub(super) physical: PhysicalDraft,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct AppearanceDraft {
    pub(super) color: String,
    pub(super) image: String,
    pub(super) image_fade: f64,
    pub(super) glossiness: f64,
    pub(super) highlights: String,
    pub(super) reflectivity_enabled: bool,
    pub(super) transparency_enabled: bool,
    pub(super) cutouts_enabled: bool,
    pub(super) self_illumination_enabled: bool,
    pub(super) bump_enabled: bool,
    pub(super) tint_enabled: bool,
}

impl Default for AppearanceDraft {
    fn default() -> Self {
        Self {
            color: "RGB(128, 128, 128)".to_owned(),
            image: "None".to_owned(),
            image_fade: 100.0,
            glossiness: 50.0,
            highlights: "Non-Metallic".to_owned(),
            reflectivity_enabled: false,
            transparency_enabled: false,
            cutouts_enabled: false,
            self_illumination_enabled: false,
            bump_enabled: false,
            tint_enabled: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct PhysicalDraft {
    pub(super) behavior: PhysicalBehavior,
    pub(super) thermal_conductivity: [f64; 3],
    pub(super) specific_heat: f64,
    pub(super) thermal_expansion: [f64; 3],
    pub(super) youngs_modulus: [f64; 3],
    pub(super) poissons_ratio: [f64; 3],
    pub(super) shear_modulus: [f64; 3],
    pub(super) density: f64,
    pub(super) damping_coefficient: f64,
    pub(super) yield_strength: f64,
    pub(super) tensile_strength: f64,
    pub(super) thermally_treated: bool,
}

impl Default for PhysicalDraft {
    fn default() -> Self {
        Self {
            behavior: PhysicalBehavior::Isotropic,
            thermal_conductivity: [1.0, 1.0, 1.0],
            specific_heat: 0.46,
            thermal_expansion: [12.0, 12.0, 12.0],
            youngs_modulus: [200.0, 200.0, 200.0],
            poissons_ratio: [0.3, 0.3, 0.3],
            shear_modulus: [79.3, 79.3, 79.3],
            density: 1.0,
            damping_coefficient: 0.0,
            yield_strength: 250.0,
            tensile_strength: 400.0,
            thermally_treated: false,
        }
    }
}

impl MaterialDraft {
    pub(super) fn for_name(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            description: "Generic material".to_owned(),
            material_type: "Generic".to_owned(),
            comments: String::new(),
            keywords: String::new(),
            manufacturer: String::new(),
            model: String::new(),
            cost: String::new(),
            url: String::new(),
            keynote: String::new(),
            mark: String::new(),
            appearance: AppearanceDraft::default(),
            physical: PhysicalDraft::default(),
        }
    }
}

#[derive(Default)]
pub(super) struct MaterialEditorUi {
    dock: DockableState,
    open_id: Option<String>,
    pub(super) tab: MaterialTab,
    pub(super) draft: Option<MaterialDraft>,
    saved: HashMap<String, MaterialDraft>,
    pub(super) comments_expanded: bool,
    save_prompt_name: String,
    save_question: SaveQuestion,
}

impl DockableWindow for MaterialEditorUi {}

impl MaterialEditorUi {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(WINDOW, WINDOW), &self.dock)
    }

    pub(super) fn is_open(&self) -> bool {
        self.open_id.is_some()
    }

    pub(super) fn has_save_prompt(&self) -> bool {
        !self.save_prompt_name.is_empty()
    }

    pub(super) fn sync_dock_open(&self) {
        self.dock.set_open(self.is_open());
    }

    pub(super) fn open(&mut self, id: &str, name: &str) {
        let base = self
            .saved
            .get(id)
            .cloned()
            .unwrap_or_else(|| MaterialDraft::for_name(name));
        self.open_id = Some(id.to_owned());
        self.draft = Some(base);
        self.tab = MaterialTab::Identity;
        self.comments_expanded = false;
        self.save_prompt_name.clear();
    }

    pub(super) fn is_dirty(&self) -> bool {
        let (Some(id), Some(draft)) = (&self.open_id, &self.draft) else {
            return false;
        };
        match self.saved.get(id) {
            Some(saved) => saved != draft,
            None => *draft != MaterialDraft::for_name(&draft.name),
        }
    }

    fn commit(&mut self) {
        if let (Some(id), Some(draft)) = (self.open_id.clone(), self.draft.clone()) {
            self.saved.insert(id, draft);
        }
    }

    fn close_discarding(&mut self) {
        self.open_id = None;
        self.draft = None;
        self.comments_expanded = false;
        self.save_prompt_name.clear();
    }

    pub(super) fn draw(&mut self, ui: &Ui) {
        let Some(title_name) = self.draft.as_ref().map(|d| d.name.clone()) else {
            return;
        };
        let title = retitled(&format!("{WINDOW}: {title_name}"), WINDOW);
        Self::fit_dockable(ui, &title, POSITION, SIZE);
        let mut keep_open = true;
        Self::dockable_window(ui, &title, &mut keep_open)
            .without_scroll()
            .build(|| self.draw_body(ui));
        if !keep_open {
            self.request_cancel();
        }
        self.draw_save_prompt(ui);
    }

    fn draw_body(&mut self, ui: &Ui) {
        self.draw_tabs(ui);
        ui.separator();
        let footer = ui.frame_height_with_spacing() + 12.;
        self.draw_active_tab(ui, footer);
        self.draw_footer(ui);
    }

    fn draw_active_tab(&mut self, ui: &Ui, footer: f32) {
        let Some(draft) = self.draft.as_mut() else {
            return;
        };
        match self.tab {
            MaterialTab::Identity => {
                material_editor_tabs::draw_identity(ui, draft, &mut self.comments_expanded, footer);
            }
            MaterialTab::Appearance => material_editor_tabs::draw_appearance(ui, draft, footer),
            MaterialTab::Physical => material_editor_tabs::draw_physical(ui, draft, footer),
        }
    }

    fn draw_tabs(&mut self, ui: &Ui) {
        for (idx, tab) in MaterialTab::ALL.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line();
            }
            if draw_tab_button(ui, tab.label(), self.tab == tab) {
                self.tab = tab;
            }
        }
    }

    fn draw_footer(&mut self, ui: &Ui) {
        ui.separator();
        let dirty = self.is_dirty();
        let ok_clicked = disabled_button(ui, "OK", dirty);
        ui.same_line();
        let cancel_clicked = button(ui, "Cancel", [70., 0.]);
        ui.same_line();
        let apply_clicked = disabled_button(ui, "Apply", dirty);
        if ok_clicked {
            self.commit();
            self.close_discarding();
        } else if apply_clicked {
            self.commit();
        } else if cancel_clicked {
            self.request_cancel();
        }
    }

    fn request_cancel(&mut self) {
        if self.is_dirty() {
            self.save_prompt_name = self
                .draft
                .as_ref()
                .map_or_else(|| "Material".to_owned(), |d| d.name.clone());
        } else {
            self.close_discarding();
        }
    }

    fn draw_save_prompt(&mut self, ui: &Ui) {
        let Some(answer) = self.save_question.draw_prompt(ui, &self.save_prompt_name) else {
            return;
        };
        match answer {
            GuiSaveAnswer::Yes => {
                self.commit();
                self.close_discarding();
            }
            GuiSaveAnswer::No => self.close_discarding(),
            GuiSaveAnswer::Cancel => self.save_prompt_name.clear(),
        }
    }
}

fn draw_tab_button(ui: &Ui, label: &str, active: bool) -> bool {
    let _highlight = active.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let clicked = button(ui, label, [0.; 2]);
    crate::accessibility::record_last_item_checked(ui, Role::Button, label, true, Some(active));
    clicked
}

pub(super) fn edit_row_button(ui: &Ui) -> bool {
    let clicked = button(ui, "Edit Material##edit-mat", [0.; 2]);
    crate::accessibility::record_button(ui, "Edit Material", true);
    clicked
}

fn disabled_button(ui: &Ui, label: &str, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    let clicked = button(ui, label, [70., 0.]);
    crate::accessibility::record_button(ui, label, enabled);
    clicked && enabled
}
