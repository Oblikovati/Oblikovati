// SPDX-License-Identifier: GPL-2.0-only
//! The legends of the color bars that the clients put in the view of a document.

use super::{
    colors::{GraphicsColors, bar_colors, check_mapper},
    store::ClientGraphicsStore,
};
use oblikovati_api::{
    types::{LEGEND_LOWER_RIGHT, LEGEND_UPPER_LEFT},
    wire::ViewportLegendSpec,
};
use oblikovati_foundation::DocumentId;

const MAX_TICKS: i64 = 32;
const MAX_BANDS: i64 = 64;
/// The number of colors that show a bar without bands.
const SMOOTH_STEPS: usize = 64;

impl ClientGraphicsStore {
    /// Add a legend, or replace the one with the same id.
    pub(crate) fn set_legend(
        &mut self,
        document: DocumentId,
        mut legend: ViewportLegendSpec,
    ) -> Result<(), String> {
        self.check_legend(&legend)?;
        if legend.placement.0.is_empty() {
            legend.placement = LEGEND_LOWER_RIGHT;
        }
        let legends = self.legends.entry(document).or_default();
        match legends.iter_mut().find(|known| known.id == legend.id) {
            Some(known) => *known = legend,
            None => legends.push(legend),
        }
        self.revision += 1;
        Ok(())
    }

    fn check_legend(&self, legend: &ViewportLegendSpec) -> Result<(), String> {
        if legend.id.trim().is_empty() || legend.title.trim().is_empty() {
            return Err(format!(
                "id {:?} and title {:?}: expected both nonempty",
                legend.id, legend.title
            ));
        }
        check_range(legend)?;
        check_counts(legend)?;
        let placement = &legend.placement;
        let corners = [LEGEND_LOWER_RIGHT, LEGEND_UPPER_LEFT];
        if !placement.0.is_empty() && !corners.contains(placement) {
            return Err(format!(
                "placement {:?}: expected one of {corners:?}",
                placement.0
            ));
        }
        self.check_legend_colors(legend)
    }

    /// A legend names a mapper or has its own one.
    fn check_legend_colors(&self, legend: &ViewportLegendSpec) -> Result<(), String> {
        let name = &legend.mapper_name;
        if !name.is_empty() && !self.is_known_mapper(name) {
            return Err(format!(
                "mapperName {name:?}: expected a registered or built-in color mapper"
            ));
        }
        match &legend.mapper {
            Some(mapper) => check_mapper(mapper),
            None if name.is_empty() => Err("no color mapper: expected mapperName or mapper".into()),
            None => Ok(()),
        }
    }

    pub(crate) fn delete_legend(&mut self, document: DocumentId, id: &str) -> Result<(), String> {
        let legends = self.legends.entry(document).or_default();
        let place = legends.iter().position(|legend| legend.id == id);
        let place =
            place.ok_or_else(|| format!("id {id:?}: expected a legend of the active document"))?;
        legends.remove(place);
        self.revision += 1;
        Ok(())
    }

    pub(crate) fn legend_list(&self, document: DocumentId) -> Vec<ViewportLegendSpec> {
        self.legends.get(&document).cloned().unwrap_or_default()
    }

    /// The visible legends, each with the colors of its bar from the least to the greatest value.
    pub(super) fn shown_legends(
        &self,
        document: DocumentId,
        palette: &dyn GraphicsColors,
    ) -> Vec<(ViewportLegendSpec, Vec<[f32; 4]>)> {
        let mut legends = self.legend_list(document);
        legends.retain(|legend| legend.visible.as_deref() != Some(&false));
        let colored = legends.into_iter().map(|legend| {
            let bands = usize::try_from(legend.discrete_bands).unwrap_or(0);
            let steps = if bands > 0 { bands } else { SMOOTH_STEPS };
            let colors = bar_colors(&legend, &self.mappers, palette, steps);
            (legend, colors)
        });
        colored.collect()
    }
}

fn check_range(legend: &ViewportLegendSpec) -> Result<(), String> {
    let (min, max) = (legend.min, legend.max);
    if !min.is_finite() || !max.is_finite() || min > max {
        return Err(format!(
            "min {min} and max {max}: expected finite min <= max"
        ));
    }
    if legend.log_scale && min <= 0.0 {
        return Err(format!(
            "min {min} with logScale: expected a positive value"
        ));
    }
    Ok(())
}

fn check_counts(legend: &ViewportLegendSpec) -> Result<(), String> {
    let counts = [
        ("tickCount", legend.tick_count, MAX_TICKS),
        ("discreteBands", legend.discrete_bands, MAX_BANDS),
    ];
    for (name, count, most) in counts {
        if !(0..=most).contains(&count) {
            return Err(format!("{name} {count}: expected 0 to {most}"));
        }
    }
    Ok(())
}
