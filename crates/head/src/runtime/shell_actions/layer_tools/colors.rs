// SPDX-License-Identifier: GPL-2.0-only
//! Layer Set Colors: a different color for each layer without one, one color, or no color (#4405).

use super::{LayerRow, LayerTarget, folders::LayerFolders};
use crate::runtime::{
    DesktopRuntime,
    object_looks::{options_panel, text_of},
    shell_actions::WireRequest,
};
use oblikovati_api::{
    types::Color,
    wire::{BodyCollectionInfo, CollectionsSetPropertiesArgs, METHOD_COLLECTIONS_SET_PROPERTIES},
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "Layers.SetColors";
const TITLE: &str = "Layer Set Colors";
/// The labels of the fields, which are also their names.
const MODE: &str = "Mode";
const COLOR: &str = "Color";
const RANDOM: &str = "Random";
const ONE: &str = "One Color";
const NONE: &str = "No Color";
/// Steps of this part of the color circle never come back to the same hue.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

type Rgb = [u8; 3];
/// A layer or a folder and its color.
type Colored = (LayerTarget, Option<Rgb>);

fn rgb_of(layer: &BodyCollectionInfo) -> Option<Rgb> {
    layer.color.as_ref().map(|it| [it.r, it.g, it.b])
}

/// A bright color with this place from 0 to 1 on the color circle.
fn hue(place: f64) -> Rgb {
    let part = |shift: f64| {
        let near = ((place * 6.0 + shift).rem_euclid(6.0) - 3.0).abs() - 1.0;
        (90.0 + 140.0 * near.clamp(0.0, 1.0)).round() as u8
    };
    [part(0.0), part(4.0), part(2.0)]
}

/// Colors that differ from each other and from the `used` ones.
fn new_colors(used: Vec<Rgb>) -> impl Iterator<Item = Rgb> {
    let places = (0_u32..).map(|step| (f64::from(step) * GOLDEN).fract());
    places.map(hue).filter(move |color| !used.contains(color))
}

fn color_panel(shown: Option<Rgb>) -> PropertyPanelSpec {
    let mode = PanelControlSpec::EnumChoice {
        id: MODE.into(),
        label: MODE.into(),
        options: [RANDOM, ONE, NONE].map(Into::into).into(),
        selected: if shown.is_some() { ONE } else { RANDOM }.into(),
        radio: false,
    };
    let color = PanelControlSpec::TextInput {
        id: COLOR.into(),
        label: COLOR.into(),
        value: shown.map_or_else(String::new, |it| it.map(|part| part.to_string()).join(" ")),
        required: false,
    };
    options_panel([COMMAND, TITLE], vec![mode, color])
}

fn mode_of(panel: &PropertyPanelSpec) -> &str {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let mode = controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { selected, .. } => Some(selected.as_str()),
        _ => None,
    });
    mode.unwrap_or(RANDOM)
}

/// Read "0 0 255" as red, green and blue.
fn typed_color(panel: &PropertyPanelSpec) -> Result<Rgb, String> {
    let text = text_of(panel, COLOR)?;
    let parts: Result<Vec<u8>, _> = text.split_whitespace().map(str::parse).collect();
    let color = parts.ok().and_then(|parts| Rgb::try_from(parts).ok());
    color.ok_or_else(|| format!("{COLOR} {text:?}: expected red, green and blue from 0 to 255"))
}

fn color_request(id: &str, [r, g, b]: Rgb) -> Result<WireRequest, String> {
    let color = Color {
        r,
        g,
        b,
        opacity: 1.0,
        ..Default::default()
    };
    let args = CollectionsSetPropertiesArgs {
        id: id.into(),
        color: Some(Box::new(color)),
        ..Default::default()
    };
    WireRequest::new(METHOD_COLLECTIONS_SET_PROPERTIES, &args)
}

/// The targets that get another color, each with that color. Random colors keep a present color.
fn color_changes(
    panel: &PropertyPanelSpec,
    targets: Vec<Colored>,
    used: Vec<Rgb>,
) -> Result<Vec<Colored>, String> {
    let one = match mode_of(panel) {
        ONE => Some(typed_color(panel)?),
        NONE => None,
        _ => {
            let plain = targets.into_iter().filter(|(_, color)| color.is_none());
            let new = plain.zip(new_colors(used));
            return Ok(new.map(|((it, _), new)| (it, Some(new))).collect());
        }
    };
    let changed = targets.into_iter().filter(|(_, color)| *color != one);
    Ok(changed.map(|(it, _)| (it, one)).collect())
}

/// Each target with its present color.
fn colored(
    targets: Vec<String>,
    folders: &LayerFolders,
    layers: &[BodyCollectionInfo],
) -> Vec<Colored> {
    let found = targets.into_iter().filter_map(|id| {
        let folder = folders
            .get(&id)
            .map(|it| (LayerTarget::Folder(id.clone()), it.color));
        folder.or_else(|| {
            let layer = layers.iter().find(|it| it.id == id)?;
            Some((LayerTarget::Layer(id), rgb_of(layer)))
        })
    });
    found.collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The panel shows the color of the first selected layer or folder.
    pub(super) fn open_layer_colors(&mut self) -> Result<(), String> {
        let (folders, layers) = (self.layer_folders()?, self.listed_layers()?);
        let chosen = self.chosen_layer_rows()?;
        let shown = colored(chosen, &folders, &layers)
            .first()
            .and_then(|(_, color)| *color);
        self.open_layer_panel(color_panel(shown));
        Ok(())
    }

    /// The selected layers and folders, or all layers when no row is selected.
    fn color_targets(&mut self) -> Result<Vec<Colored>, String> {
        let (folders, layers) = (self.layer_folders()?, self.listed_layers()?);
        let mut ids = self.chosen_layer_rows()?;
        if ids.is_empty() {
            let rows = folders.rows(&layers).into_iter();
            let own = rows.filter_map(|row| match row {
                LayerRow::Layer(_, layer) => Some(layer.id.clone()),
                LayerRow::Folder(..) => None,
            });
            ids = own.collect();
        }
        Ok(colored(ids, &folders, &layers))
    }

    pub(super) fn commit_layer_colors(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let targets = self.color_targets()?;
        let count = targets.len();
        let used = self.listed_layers()?.iter().filter_map(rgb_of).collect();
        let changes = color_changes(panel, targets, used)?;
        let changed = changes.len();
        if changed > 0 {
            self.in_one_step(TITLE, |rt| rt.write_layer_colors(changes))?;
        }
        self.status_message = format!("Colors of {changed} of {count} layers changed");
        Ok(())
    }

    fn write_layer_colors(&mut self, changes: Vec<Colored>) -> Result<(), String> {
        let mut folders = self.layer_folders()?;
        let before = folders.clone();
        for (target, color) in changes {
            match target {
                LayerTarget::Layer(id) => self.write_layer_color(&id, color)?,
                LayerTarget::Folder(id) => {
                    if let Some(folder) = folders.get_mut(&id) {
                        folder.color = color;
                    }
                }
            }
        }
        self.write_layer_folders(&before, &folders)
    }

    fn write_layer_color(&mut self, id: &str, color: Option<Rgb>) -> Result<(), String> {
        match color {
            Some(color) => self.request_reply(&color_request(id, color)?).map(|_| ()),
            None => self.clear_layer_color(id),
        }
    }

    /// A request without a color changes nothing, thus the API cannot take a color away.
    fn clear_layer_color(&mut self, id: &str) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Layer Set Colors: expected an open part")?;
        let cleared = self
            .workspace
            .edit_part(document, TITLE, |part| Ok(part.clear_collection_color(id)));
        match cleared.map_err(|cause| cause.to_string())? {
            (true, _) => Ok(()),
            (false, _) => Err(format!("layer {id:?}: expected a layer of the part")),
        }
    }
}

#[cfg(test)]
#[path = "colors_tests.rs"]
mod tests;
