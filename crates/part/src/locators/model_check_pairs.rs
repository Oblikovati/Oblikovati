// SPDX-License-Identifier: GPL-2.0-only
//! The checks that compare the surfaces and the curves with each other (#4405).

use super::{
    model_check::{ModelCheck, ModelDefect},
    model_check_breaks::Found,
    model_check_fields::DUPLICATES,
    model_check_form::ControlForm,
    model_check_objects::CheckedObject,
    model_check_panel::Check,
};
use crate::{
    kernel::body_queries::{
        curve_ends::curve_ends,
        face_borders::{FaceBorder, face_borders},
        span_sizes::curve_form,
        transfer_form::transfer_form,
    },
    tolerances::CONFUSION_TOL,
    vec3::{dist, dot},
};

type Vec3 = [f64; 3];

/// Two borders are neighbours up to this distance in cm: ten times the usual tolerance of the position,
/// thus the user also sees a gap that is too large.
const NEIGHBOUR: f64 = 0.01; // tol:sew

/// An object with its control points and the borders of a surface.
struct Compared<'a> {
    object: &'a CheckedObject,
    form: ControlForm,
    borders: Vec<FaceBorder>,
}

fn compared(object: &CheckedObject) -> Result<Compared<'_>, String> {
    let (form, borders) = match object.is_curve {
        true => (
            ControlForm::of_curve(&curve_form(&object.shape)?),
            Vec::new(),
        ),
        false => (
            ControlForm::of_surface(&transfer_form(&object.shape)?),
            face_borders(&object.shape)?,
        ),
    };
    Ok(Compared {
        object,
        form,
        borders,
    })
}

impl Compared<'_> {
    /// A trim makes different objects from one surface, thus the borders count too.
    fn is_copy_of(&self, other: &Self, reach: f64) -> bool {
        let has = |border: &FaceBorder| other.borders.iter().any(|it| it.is_at(border, reach));
        self.object.is_curve == other.object.is_curve
            && self.borders.len() == other.borders.len()
            && self.form.is_copy_of(&other.form, reach)
            && self.borders.iter().all(has)
    }

    fn defect(
        &self,
        (check, name): (Check, &str),
        texts: [String; 2],
    ) -> Result<ModelDefect, String> {
        let found = Found::new(check, name, texts, self.object.middle()?);
        Ok(self.object.defect(found))
    }
}

/// The index of an object and the one of its border, for each border in the order of its middle along X.
fn borders_in_order(all: &[Compared<'_>]) -> Vec<(usize, usize)> {
    let items = all.iter().enumerate();
    let borders =
        items.flat_map(|(index, item)| (0..item.borders.len()).map(move |border| (index, border)));
    let mut order: Vec<_> = borders.collect();
    order.sort_by(|a, b| middle_x(all, *a).total_cmp(&middle_x(all, *b)));
    order
}

fn middle_x(all: &[Compared<'_>], (item, border): (usize, usize)) -> f64 {
    all[item].borders[border].places[1][0]
}

/// A problem without a value in its name; the table tells what is wrong.
fn wrong_normal((check, name): (Check, &str), limit: &str, at: Vec3) -> Found {
    Found {
        value: format!("not {limit}"),
        ..Found::new(check, name, [String::new(), limit.to_owned()], at)
    }
}

/// One surface of a body has `count` regions.
fn regions_defect(item: &Compared<'_>, count: usize) -> Result<ModelDefect, String> {
    let texts = [count.to_string(), "1".into()];
    let middle = item.object.middle()?;
    let found = Found::new(Check::TrimRegions, "Trim Regions", texts, middle);
    Ok(item.object.defect(found.measured([count as f64, 1.0], "")))
}

impl ModelCheck<'_> {
    pub(super) fn pair_defects(
        &self,
        objects: &[CheckedObject],
    ) -> Result<Vec<ModelDefect>, String> {
        if !self.compares_objects() {
            return Ok(Vec::new());
        }
        let all = objects
            .iter()
            .map(compared)
            .collect::<Result<Vec<_>, _>>()?;
        let mut found = self.duplicates(&all)?;
        found.extend(self.trim_regions(&all)?);
        found.extend(self.border_defects(&all));
        found.extend(self.curve_gaps(objects)?);
        Ok(found)
    }

    fn compares_objects(&self) -> bool {
        let pairs = [Check::TrimRegions, Check::Boundary];
        DUPLICATES.of(self.options) != 2
            || pairs.iter().any(|check| check.is_on(self.options))
            || self.checks_normals().contains(&true)
    }

    /// The second object of two equal ones has the problem.
    fn duplicates(&self, all: &[Compared<'_>]) -> Result<Vec<ModelDefect>, String> {
        let (name, limit, reach): (&str, String, f64) = match DUPLICATES.of(self.options) {
            0 => ("Duplicate", self.length(self.limits[0]), self.limits[0]),
            1 => ("Copy", "no copy".to_owned(), CONFUSION_TOL),
            _ => return Ok(Vec::new()),
        };
        let mut found = Vec::new();
        for (index, item) in all.iter().enumerate() {
            let mut before = all[..index].iter();
            if let Some(first) = before.find(|first| item.is_copy_of(first, reach)) {
                let texts = [format!("of {}", first.object.name), limit.clone()];
                found.push(item.defect((Check::Duplicates, name), texts)?);
            }
        }
        Ok(found)
    }

    /// The surfaces of one body that are parts of one surface.
    fn trim_regions(&self, all: &[Compared<'_>]) -> Result<Vec<ModelDefect>, String> {
        let mut found = Vec::new();
        if !Check::TrimRegions.is_on(self.options) {
            return Ok(found);
        }
        for (index, item) in all.iter().enumerate() {
            let is_part = |other: &&Compared<'_>| {
                other.object.body == item.object.body
                    && !item.object.is_curve
                    && item.form.is_copy_of(&other.form, CONFUSION_TOL)
            };
            let others = all[index + 1..].iter().filter(is_part).count();
            if others > 0 && !all[..index].iter().any(|it| is_part(&it)) {
                found.push(regions_defect(item, others + 1)?);
            }
        }
        Ok(found)
    }

    /// The checks of the shown normals and of the ones of the surfaces. Short edges come first.
    fn checks_normals(&self) -> [bool; 2] {
        let is_free = !Check::ShortEdges.is_on(self.options);
        [Check::VisualNormals, Check::GeometricNormals]
            .map(|check| is_free && check.is_on(self.options))
    }

    fn border_defects(&self, all: &[Compared<'_>]) -> Vec<ModelDefect> {
        let order = borders_in_order(all);
        let middle = |it: &(usize, usize)| middle_x(all, *it);
        let mut found = Vec::new();
        for (index, first) in order.iter().enumerate() {
            let near = order[index + 1..]
                .iter()
                .take_while(|it| middle(it) - middle(first) <= NEIGHBOUR);
            for second in near.filter(|it| it.0 != first.0) {
                let pair = [first, second].map(|it| (&all[it.0], &all[it.0].borders[it.1]));
                found.extend(self.defects_between(pair));
            }
        }
        found
    }

    fn defects_between(&self, [a, b]: [(&Compared<'_>, &FaceBorder); 2]) -> Vec<ModelDefect> {
        if !a.1.is_at(b.1, NEIGHBOUR) {
            return Vec::new();
        }
        let normals = [
            (Check::VisualNormals, "Visual Normal"),
            (Check::GeometricNormals, "Geometric Normal"),
        ];
        let is_on = self.checks_normals();
        // Two borders of a consistent shell go along their common edge in opposite directions.
        let turns = [a, b].map(|it| it.1.directions());
        let wrong =
            (0..2).filter(|side| is_on[*side] && dot(turns[0][*side], turns[1][*side]) > 0.0);
        let limit = format!("as {}", a.0.object.name);
        let wrong = wrong.map(|side| wrong_normal(normals[side], &limit, b.1.places[1]));
        let gap = self.wide_gap(a.1.gap_to(b.1));
        let gap = gap.filter(|_| Check::Boundary.is_on(self.options));
        wrong.chain(gap).map(|it| b.0.object.defect(it)).collect()
    }

    fn wide_gap(&self, (gap, at): (f64, Vec3)) -> Option<Found> {
        let limit = self.limits[0];
        (gap > limit).then(|| {
            let wide = self.sized((Check::Boundary, "Boundary Gap"), [gap, limit], at);
            wide.worse_by(gap / limit)
        })
    }

    /// The ends of two curves that are near but do not touch.
    fn curve_gaps(&self, objects: &[CheckedObject]) -> Result<Vec<ModelDefect>, String> {
        let mut found = Vec::new();
        if !Check::Boundary.is_on(self.options) {
            return Ok(found);
        }
        let mut before: Vec<Vec3> = Vec::new();
        for object in objects.iter().filter(|it| it.is_curve) {
            let ends = curve_ends(&object.shape)?.map(|end| end.at);
            for at in ends {
                let gaps = before.iter().map(|other| dist(at, *other));
                let gap = gaps.min_by(f64::total_cmp).filter(|gap| *gap <= NEIGHBOUR);
                let wide = gap.and_then(|gap| self.wide_gap((gap, at)));
                found.extend(wide.map(|it| object.defect(it)));
            }
            before.extend(ends);
        }
        Ok(found)
    }
}
