// SPDX-License-Identifier: GPL-2.0-only
//! The assets of the active part in the Material & Appearance panel (#4393).

use crate::{GuiAssetChoice, GuiModelBrowser};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

/// The API has no call that removes an asset, thus only a part without one offers this row.
const NOT_ASSIGNED: &str = "Not assigned";
const NO_PART: &str = "Open a part to browse its assets";

/// The assets that the panel shows as chosen; `None` is an asset that the part does not have.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChosenAssets {
    pub material: Option<String>,
    pub appearance: Option<String>,
}

/// The controls of the panel for the active part, with the assets whose names contain `filter`.
/// `pending` has the assets that the user chose and did not apply; a filter must not drop them.
///
/// # Example
/// ```
/// use oblikovati_gui::{
///     GuiAssetChoice, GuiModelBrowser, declarative::{ChosenAssets, asset_panel_sections},
/// };
/// let steel = GuiAssetChoice { id: "steel".into(), name: "Steel".into(), ..Default::default() };
/// let part = GuiModelBrowser { materials: vec![steel], ..Default::default() };
/// assert_eq!(asset_panel_sections(Some(&part), &ChosenAssets::default(), "ste")[0].controls.len(), 3);
/// ```
pub fn asset_panel_sections(
    part: Option<&GuiModelBrowser>,
    pending: &ChosenAssets,
    filter: &str,
) -> Vec<PanelSection> {
    let empty = GuiModelBrowser::default();
    let (assets, none) = part.map_or((&empty, NO_PART), |part| (part, NOT_ASSIGNED));
    let pending = [&pending.material, &pending.appearance];
    let rows = lists(assets).into_iter().zip(pending);
    let rows = rows.map(|(list, pending)| list.control(pending.as_deref(), none, filter));
    vec![PanelSection {
        id: "assets".into(),
        title: "Material & Appearance".into(),
        collapsed: false,
        controls: std::iter::once(search_field(filter)).chain(rows).collect(),
    }]
}

fn search_field(filter: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: "filter".into(),
        label: "Search Filter".into(),
        value: filter.into(),
        required: false,
    }
}

/// The asset identities that the user chose in the panel.
///
/// # Example
/// ```
/// use oblikovati_command_core::PropertyPanelSpec;
/// use oblikovati_gui::{
///     GuiModelBrowser, declarative::{ChosenAssets, asset_panel_sections, read_asset_panel},
/// };
/// let part = GuiModelBrowser::default();
/// let mut panel = PropertyPanelSpec::new("Shell.MaterialAppearanceBrowser", "Assets");
/// panel.sections = asset_panel_sections(Some(&part), &ChosenAssets::default(), "");
/// assert_eq!(read_asset_panel(&panel, &part).unwrap().material, None);
/// ```
pub fn read_asset_panel(
    panel: &PropertyPanelSpec,
    part: &GuiModelBrowser,
) -> Result<ChosenAssets, String> {
    let [material, appearance] = lists(part).map(|list| list.chosen(panel));
    Ok(ChosenAssets {
        material: material?,
        appearance: appearance?,
    })
}

struct AssetList<'a> {
    id: &'static str,
    label: &'static str,
    choices: &'a [GuiAssetChoice],
    assigned: Option<&'a str>,
}

fn lists(part: &GuiModelBrowser) -> [AssetList<'_>; 2] {
    let material = AssetList {
        id: "material",
        label: "Material",
        choices: &part.materials,
        assigned: part.part_material.as_deref(),
    };
    let appearance = AssetList {
        id: "appearance",
        label: "Appearance",
        choices: &part.appearances,
        assigned: part.part_appearance.as_deref(),
    };
    [material, appearance]
}

impl AssetList<'_> {
    fn control(&self, pending: Option<&str>, none: &str, filter: &str) -> PanelControlSpec {
        let current = pending.or(self.assigned);
        PanelControlSpec::EnumChoice {
            id: self.id.into(),
            label: self.label.into(),
            options: self.options(current, none, filter),
            selected: current.map_or_else(|| none.to_owned(), |id| self.name_of(id)),
            radio: false,
        }
    }

    /// The current asset stays in the list when the filter hides it, because the panel shows it.
    fn options(&self, current: Option<&str>, none: &str, filter: &str) -> Vec<String> {
        let needle = filter.trim().to_lowercase();
        let is_shown = |choice: &&GuiAssetChoice| {
            Some(choice.id.as_str()) == current || choice.name.to_lowercase().contains(&needle)
        };
        let unassigned = self.assigned.is_none().then(|| none.to_owned());
        let shown = self.choices.iter().filter(is_shown);
        let shown = shown.map(|choice| self.row(choice));
        unassigned.into_iter().chain(shown).collect()
    }

    fn name_of(&self, id: &str) -> String {
        let found = self.choices.iter().find(|choice| choice.id == id);
        found.map_or_else(|| id.to_owned(), |choice| self.row(choice))
    }

    /// Two assets can have one name; then the identity tells them apart.
    fn row(&self, choice: &GuiAssetChoice) -> String {
        let same = |other: &&GuiAssetChoice| other.name == choice.name;
        match self.choices.iter().filter(same).count() {
            0 | 1 => choice.name.clone(),
            _ => format!("{} ({})", choice.name, choice.id),
        }
    }

    fn chosen(&self, panel: &PropertyPanelSpec) -> Result<Option<String>, String> {
        let row = selected(panel, self.id);
        let row = row.ok_or_else(|| format!("{}: expected a choice, got none", self.id))?;
        if row == NOT_ASSIGNED {
            return Ok(None);
        }
        let mut choices = self.choices.iter();
        let found = choices.find(|choice| self.row(choice) == row || choice.id == row);
        let found = found.ok_or_else(|| self.unknown(row))?;
        Ok(Some(found.id.clone()))
    }

    fn unknown(&self, row: &str) -> String {
        let names: Vec<_> = self.choices.iter().map(|choice| &choice.name).collect();
        format!("{} {row:?}: expected one of {names:?}", self.id)
    }
}

fn selected<'a>(panel: &'a PropertyPanelSpec, wanted: &str) -> Option<&'a str> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == wanted => {
            Some(selected.as_str())
        }
        _ => None,
    })
}
