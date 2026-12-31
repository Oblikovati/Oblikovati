// SPDX-License-Identifier: GPL-2.0-only
//! The sketch items at one pixel: those of the open 3D sketch, and those of the other visible
//! sketches with the name of their sketch (#4430).

use super::{CONSTRAINT, SpatialItem};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_workspace::DocumentFiles;

/// An item, and its name in a list without its number.
pub(super) type Row = (SpatialItem, String);

const AUX_CURVE_KEYS: [&str; 3] = [
    crate::runtime::selected_strokes::HELIX_AXIS_KEY,
    crate::runtime::selected_strokes::SPLINE_POLYGON_KEY,
    crate::runtime::selected_strokes::SPLINE_HANDLE_KEY,
];

/// A view line, and the pick radius at its start with the growth per centimeter.
type SightLine = ([[f64; 3]; 2], [f64; 2]);

/// The curves of the closed 3D sketches at a click.
#[derive(Default)]
pub(super) struct ClosedCurves {
    pub(super) through: Vec<Row>,
    pub(super) ending: Vec<Row>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The text of a dimension is in front of the geometry. Its extension lines start at the
    /// geometry, thus they come last.
    pub(super) fn spatial_items_at(&mut self, pixel: [i32; 2]) -> Result<Vec<Row>, String> {
        let point = self.own_spatial_item(SelectorKind::Vertex, "point:", pixel)?;
        let dimensions = self.spatial_dimensions_at(pixel);
        let mut items: Vec<_> = dimensions.texts.into_iter().map(dimension_row).collect();
        let marks = self.spatial_marks_at(pixel, point).into_iter();
        items.extend(marks.map(|id| (SpatialItem::Mark(id), CONSTRAINT.to_owned())));
        items.extend(point.map(|id| self.point_row(id)));
        self.append_spatial_curves(pixel, &mut items)?;
        let closed = self.closed_curves_at(pixel)?;
        items.extend(closed.ending.into_iter().chain(closed.through));
        items.extend(self.planar_rows_at(pixel)?);
        items.extend(dimensions.lines.into_iter().map(dimension_row));
        Ok(items)
    }

    /// A point can be in a different 3D sketch than the open one.
    pub(super) fn point_row(&self, id: u64) -> Row {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let owner = part.and_then(|part| part.document().sketches().spatial_item_owner(id));
        entity_row("point:", "Point", &self.name_of_spatial_sketch(owner), id)
    }

    fn append_spatial_curves(&self, pixel: [i32; 2], items: &mut Vec<Row>) -> Result<(), String> {
        let (line, aperture) = self.sight_line(pixel)?;
        let Some(part) = self.workspace.active_document().and_then(|it| it.as_part()) else {
            return Ok(());
        };
        let sketches = part.document().sketches();
        let near = |at| ray_near(line, aperture, at);
        let sketch = self.spatial_sketch_name();
        let curves = sketches.spatial_curves_at(line, near).into_iter();
        items.extend(curves.map(|(id, _)| entity_row("entity:", "Curve", &sketch, id)));
        let helps = [
            sketches.spatial_helix_axis_at(line, near),
            sketches.spatial_spline_polygon_at(line, near),
            sketches.spatial_spline_handle_at(line, near),
        ];
        let helps = helps.map(|hit| hit.map(|(id, _)| id));
        items.extend(help_rows(helps, &sketch));
        Ok(())
    }

    /// The curves of the visible 3D sketches that are not open.
    pub(super) fn closed_curves_at(&self, pixel: [i32; 2]) -> Result<ClosedCurves, String> {
        let (line, aperture) = self.sight_line(pixel)?;
        let near = |at| ray_near(line, aperture, at);
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let hits = part.map(|part| {
            let sketches = part.document().sketches();
            sketches.closed_spatial_curves_at(line, near)
        });
        let mut found = ClosedCurves::default();
        for (sketch, id, ends_here) in hits.unwrap_or_default() {
            let name = self.name_of_spatial_sketch(Some(sketch));
            let row = entity_row("entity:", "Curve", &name, id);
            match ends_here {
                true => found.ending.push(row),
                false => found.through.push(row),
            }
        }
        Ok(found)
    }

    /// The number and the name of each curve of a visible 3D sketch at `pixel`. A view without a
    /// sight line has none.
    pub(in crate::runtime) fn closed_curve_names_at(&self, pixel: [i32; 2]) -> Vec<(u64, String)> {
        let found = self.closed_curves_at(pixel).unwrap_or_default();
        let rows = found.ending.into_iter().chain(found.through);
        rows.filter_map(|(item, name)| {
            let SpatialItem::Entity(item) = item else {
                return None;
            };
            Some((item.strip_prefix("entity:")?.parse().ok()?, name))
        })
        .collect()
    }

    /// The points and the curves of the visible 2D sketches.
    pub(super) fn planar_rows_at(&mut self, pixel: [i32; 2]) -> Result<Vec<Row>, String> {
        let (line, aperture) = self.sight_line(pixel)?;
        let found = self.workspace.pick_visible_planar_items(line, aperture);
        let found = found.into_iter();
        Ok(found
            .map(|(item, name)| (SpatialItem::Entity(item), name))
            .collect())
    }

    fn sight_line(&self, pixel: [i32; 2]) -> Result<SightLine, String> {
        let ((ray, _), aperture) = self.pick_sight(pixel)?;
        Ok(([ray.origin, ray.direction], aperture))
    }
}

fn dimension_row(item: String) -> Row {
    (SpatialItem::Entity(item), CONSTRAINT.to_owned())
}

fn help_rows(ids: [Option<u64>; 3], sketch: &str) -> impl Iterator<Item = Row> {
    let helps = AUX_CURVE_KEYS.into_iter().zip(ids);
    helps.filter_map(move |(key, id)| Some(entity_row(key, "Curve", sketch, id?)))
}

fn entity_row(prefix: &str, word: &str, sketch: &str, id: u64) -> Row {
    let item = SpatialItem::Entity(format!("{prefix}{id}"));
    (item, format!("{word} ({sketch})"))
}

/// The distance of `at` from the view line, when a click there selects it.
fn ray_near([origin, dir]: [[f64; 3]; 2], aperture: [f64; 2], at: [f64; 3]) -> Option<f64> {
    let side = [0, 1, 2].map(|axis| at[axis] - origin[axis]);
    let reach: f64 = (0..3).map(|axis| side[axis] * dir[axis]).sum();
    if reach < 0.0 {
        return None;
    }
    let beside = [0, 1, 2].map(|axis| side[axis] - reach * dir[axis]);
    let distance = beside.iter().map(|part| part * part).sum::<f64>().sqrt();
    (distance <= aperture[0] + reach * aperture[1]).then_some(distance)
}
