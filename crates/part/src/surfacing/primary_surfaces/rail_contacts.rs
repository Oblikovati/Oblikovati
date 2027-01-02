// SPDX-License-Identifier: GPL-2.0-only
//! Where the generation curves of a rail surface meet the rails (#4405).

use super::rail_shape::{SingleRail, SweepPivot};
use crate::{
    surfacing::{
        align_rebuild::curve_math::closest_point, curve_tools::reverse_curve, curves::NurbsCurve3D,
    },
    vec3,
};

/// A generation curve must touch a rail.
pub(super) const CONTACT_CM: f64 = 1.0e-3; // tol:coincidence — 0.01 mm, the limit in the behaviour document
/// Two contacts that are nearer on the rail are one place.
const SAME_PLACE: f64 = 1.0e-6; // tol:parameter — a part of the rail, which goes from 0 to 1
/// Places on a rail where the search for the nearest place starts.
const STARTS: usize = 64;

/// One or two rails, each with a parameter from 0 to 1.
pub(super) struct RailPair {
    pub(super) first: NurbsCurve3D,
    pub(super) second: Option<NurbsCurve3D>,
    pub(super) single: SingleRail,
}

/// The parameter of a generation curve on the first rail and on the second rail.
pub(super) type Contact = (f64, Option<f64>);

impl RailPair {
    pub(super) fn new(
        first: &NurbsCurve3D,
        second: Option<&NurbsCurve3D>,
        single: SingleRail,
    ) -> Self {
        Self {
            single,
            first: first.normalized_domain(),
            second: second.map(NurbsCurve3D::normalized_domain),
        }
    }

    fn contact(&self, number: usize, curve: &NurbsCurve3D) -> Result<Contact, String> {
        let (start, end) = ends(curve);
        let Some(second) = &self.second else {
            return Ok((self.place_on_one_rail(number, [start, end])?, None));
        };
        let first = touching(number, "first rail", nearest_place(&self.first, start))?;
        let second = touching(number, "second rail", nearest_place(second, end))?;
        Ok((first, Some(second)))
    }

    fn place_on_one_rail(&self, number: usize, ends: [[f64; 3]; 2]) -> Result<f64, String> {
        let [start, end] = ends.map(|end| nearest_place(&self.first, end));
        match self.single.pivot {
            SweepPivot::Closest => touching(number, "rail", nearer(start, end)),
            SweepPivot::OffCurve => Ok(nearer(start, end).0),
            SweepPivot::OnCurve => Ok(self.single.rail_pivot),
        }
    }

    /// The curve with its start at the first rail.
    fn oriented(&self, curve: &NurbsCurve3D) -> NurbsCurve3D {
        let (start, end) = ends(curve);
        let gap = |rail: &NurbsCurve3D, point| nearest_place(rail, point).1;
        let is_turned = self.second.as_ref().is_some_and(|second| {
            let turned = gap(&self.first, end) + gap(second, start);
            turned < gap(&self.first, start) + gap(second, end)
        });
        turned_if(is_turned, curve)
    }

    /// The user cannot see the direction of a rail, thus the rails turn when each curve is before
    /// the previous one.
    fn turned_first(self, contacts: &mut [Contact]) -> Self {
        let is_falling = contacts.len() > 1 && contacts.windows(2).all(|two| two[1].0 < two[0].0);
        if !is_falling {
            return self;
        }
        contacts.iter_mut().for_each(|it| it.0 = 1.0 - it.0);
        Self {
            first: reverse_curve(&self.first),
            ..self
        }
    }

    /// The second rail gets the direction of the first one.
    fn turned_second(self, contacts: &mut [Contact]) -> Self {
        let Some(second) = self.second.as_ref() else {
            return self;
        };
        if !is_opposed(contacts) {
            return self;
        }
        contacts
            .iter_mut()
            .for_each(|it| it.1 = it.1.map(|at| 1.0 - at));
        Self {
            second: Some(reverse_curve(second)),
            ..self
        }
    }
}

/// True when the contacts on the second rail go in the direction opposite to those on the first.
fn is_opposed(contacts: &[Contact]) -> bool {
    let second = |contact: &Contact| contact.1.unwrap_or(contact.0);
    match contacts {
        [only] => (second(only) - only.0).abs() > (1.0 - second(only) - only.0).abs(),
        many => second(&many[many.len() - 1]) < second(&many[0]),
    }
}

/// The rails, the generation curves with one direction, and the contacts, which rise on each rail.
pub(super) fn prepared_generations(
    generations: &[NurbsCurve3D],
    rails: RailPair,
) -> Result<(RailPair, Vec<NurbsCurve3D>, Vec<Contact>), String> {
    let Some(shape) = generations.first() else {
        return Err("generation curves: expected at least 1, got 0".into());
    };
    let one_direction = |it: &NurbsCurve3D| match rails.second {
        Some(_) => rails.oriented(it),
        None => turned_if(is_against(shape, it), it),
    };
    let curves: Vec<_> = generations.iter().map(one_direction).collect();
    let numbered = curves.iter().enumerate();
    let contacts = numbered.map(|(index, curve)| rails.contact(index + 1, curve));
    let mut contacts = contacts.collect::<Result<Vec<_>, _>>()?;
    let rails = rails.turned_first(&mut contacts);
    let rails = rails.turned_second(&mut contacts);
    require_order(&contacts)?;
    Ok((rails, curves, contacts))
}

fn is_against(shape: &NurbsCurve3D, curve: &NurbsCurve3D) -> bool {
    let along = |(start, end)| vec3::sub(end, start);
    vec3::dot(along(ends(shape)), along(ends(curve))) < 0.0
}

fn require_order(contacts: &[Contact]) -> Result<(), String> {
    let is_after = |next: f64, last: f64| next > last + SAME_PLACE;
    for (index, two) in contacts.windows(2).enumerate() {
        let second = two[1].1.zip(two[0].1);
        if !is_after(two[1].0, two[0].0) || second.is_some_and(|(next, last)| !is_after(next, last))
        {
            return Err(format!(
                "Generation curves are out of order: curve {} must come after curve {} on each rail",
                index + 2,
                index + 1
            ));
        }
    }
    Ok(())
}

fn touching(number: usize, rail: &str, (place, gap): (f64, f64)) -> Result<f64, String> {
    match gap <= CONTACT_CM {
        true => Ok(place),
        false => Err(format!(
            "generation curve {number} and the {rail} must intersect: the gap is {gap:.4} cm, \
             expected at most {CONTACT_CM} cm"
        )),
    }
}

fn turned_if(is_turned: bool, curve: &NurbsCurve3D) -> NurbsCurve3D {
    match is_turned {
        true => reverse_curve(curve),
        false => curve.clone(),
    }
}

fn ends(curve: &NurbsCurve3D) -> ([f64; 3], [f64; 3]) {
    let (start, end) = curve.domain();
    (curve.eval(start), curve.eval(end))
}

fn nearer(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    if b.1 < a.1 { b } else { a }
}

/// The parameter of the place on `rail` nearest to `point`, and its distance.
fn nearest_place(rail: &NurbsCurve3D, point: [f64; 3]) -> (f64, f64) {
    let starts = (0..=STARTS).map(|step| step as f64 / STARTS as f64);
    let distance = |at: &f64| vec3::dist(rail.eval(*at), point);
    let start = starts.min_by(|a, b| distance(a).total_cmp(&distance(b)));
    closest_point(rail, point, start.unwrap_or_default())
}
