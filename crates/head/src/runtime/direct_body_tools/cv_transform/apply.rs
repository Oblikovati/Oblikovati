// SPDX-License-Identifier: GPL-2.0-only
//! The change of the picked control vertices (CVs) in the document (#4405).

use super::{
    DesktopRuntime, NAME,
    choices::{Choices, Mode, PivotAt, RADIUS, Transform},
    motion::{Axes, Place, WORLD, centroid, nearest, share, view_axes},
};
use crate::runtime::direct_body_tools::cv_moves::{CvStep, cv_parts};
use oblikovati_api::{
    types::BSplineSurfaceDef,
    wire::{
        BodyInfo, FACE_EVAL_CLOSEST_POINT, FACE_EVAL_POINT_AT_PARAM, FindUsingRayArgs,
        FindUsingRayResult, METHOD_BODY_FIND_USING_RAY, ViewportPickedEvent,
    },
};
use oblikovati_foundation::{Dimension, Vec3};
use oblikovati_workspace::DocumentFiles;

const MM_IN_CM: f64 = 10.0;
/// The steps are along the axes of the part.
const WORLD_FRAME: &str = "world";

/// A CV that the tool changes. The place is in mm.
#[derive(Clone, Debug)]
pub(super) struct MovingCv {
    item: String,
    at: Place,
    /// 1 for a picked CV, and less for one that follows it.
    share: f64,
}

impl MovingCv {
    fn is_picked(&self) -> bool {
        self.share >= 1.0
    }

    /// The keys of its body and of its face.
    fn owner(&self) -> [&str; 2] {
        let mut words = self.item.split(':').skip(1);
        [(); 2].map(|()| words.next().unwrap_or_default())
    }

    /// The way to `target`, or the part of it that the CV follows.
    fn toward(&self, target: Place) -> Place {
        match self.is_picked() {
            true => target,
            false => Vec3::lerp(self.at, target, self.share),
        }
    }
}

fn mm(place_cm: Place) -> Place {
    Vec3::scale(place_cm, MM_IN_CM)
}

fn cm(place_mm: Place) -> Place {
    Vec3::scale(place_mm, 1.0 / MM_IN_CM)
}

fn triples(flat: Option<Vec<f64>>) -> Vec<Place> {
    let flat = flat.unwrap_or_default();
    flat.as_chunks::<3>().0.to_vec()
}

fn steps_to(cvs: &[MovingCv], targets: &[Place]) -> Vec<CvStep> {
    let steps = cvs.iter().zip(targets);
    let steps = steps.map(|(cv, target)| CvStep {
        item: cv.item.clone(),
        by: Vec3::sub(*target, cv.at).map(|step| format!("{step} mm")),
        is_picked: cv.is_picked(),
    });
    steps.collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The picked CVs of surfaces in the sequence of the picks; the last one is the active CV.
    pub(super) fn picked_points(&mut self) -> Result<Vec<MovingCv>, String> {
        let items = self.selected_model_items().to_vec();
        let items = items.into_iter().filter(|item| cv_parts(item).is_some());
        let mut points = Vec::new();
        for item in items {
            let at = mm(self.vertex_place(&item)?);
            points.push(MovingCv {
                item,
                at,
                share: 1.0,
            });
        }
        match points.is_empty() {
            true => Err(format!("{NAME}: pick CVs of a surface first")),
            false => Ok(points),
        }
    }

    /// Change the picked CVs by the values, as one undo step.
    pub(super) fn transform_cvs(
        &mut self,
        choices: &Choices,
        values: [f64; 3],
        is_absolute: bool,
    ) -> Result<(), String> {
        if choices.mode == Mode::Project {
            return Err(format!("{NAME}: {}", choices.prompt()));
        }
        let picked = self.picked_points()?;
        let values = match is_absolute {
            true => steps_to_place(choices, &picked, values),
            false => values,
        };
        let cvs = self.with_followers(choices, picked)?;
        let targets = self.targets_of(choices, &cvs, choices.unlocked(values))?;
        self.put_cvs(&cvs, &targets)
    }

    /// Where each CV goes, in mm.
    fn targets_of(
        &mut self,
        choices: &Choices,
        cvs: &[MovingCv],
        values: [f64; 3],
    ) -> Result<Vec<Place>, String> {
        let pivot = self.present_pivot(choices)?;
        let motion = choices.transform.motion();
        let axes = self.axes_of(choices.mode, cvs)?;
        let targets = cvs.iter().zip(axes);
        let targets = targets.map(|(cv, axes)| cv.toward(motion.apply(cv.at, axes, pivot, values)));
        let targets: Vec<Place> = targets.collect();
        match choices.mode {
            Mode::Slide => self.back_on_surfaces(cvs, &targets),
            _ => Ok(targets),
        }
    }

    /// In mm. Without a picked CV the pivot can only be a picked point.
    pub(super) fn present_pivot(&mut self, choices: &Choices) -> Result<Place, String> {
        if choices.pivot == PivotAt::Picked {
            return Ok(choices.pivot_place);
        }
        let picked = places(&self.picked_points()?);
        let active = picked.last().copied().unwrap_or_default();
        Ok(match choices.pivot {
            PivotAt::Centroid => centroid(&picked),
            PivotAt::ActiveCv | PivotAt::Picked => active,
        })
    }

    /// The radius of Prop Mod in mm.
    pub(super) fn falloff_radius(&self, choices: &Choices) -> Result<f64, String> {
        let radius = self.typed_value(&choices.radius, Dimension::Length)? * MM_IN_CM;
        match radius > 0.0 {
            true => Ok(radius),
            false => Err(format!(
                "{RADIUS} {:?}: expected more than 0",
                choices.radius
            )),
        }
    }

    /// The picked CVs, and for Prop Mod the other CVs of their surfaces in the radius.
    fn with_followers(
        &mut self,
        choices: &Choices,
        picked: Vec<MovingCv>,
    ) -> Result<Vec<MovingCv>, String> {
        if choices.transform != Transform::PropMod {
            return Ok(picked);
        }
        let radius = self.falloff_radius(choices)?;
        let mut all = picked.clone();
        for centre in &picked {
            for (item, at) in self.vertices_beside(&centre.item)? {
                let follower = follower(&picked, item, mm(at), radius);
                let new = follower.filter(|it| !all.iter().any(|known| known.item == it.item));
                all.extend(new);
            }
        }
        Ok(all)
    }

    /// The directions of the three numbers at each CV.
    fn axes_of(&mut self, mode: Mode, cvs: &[MovingCv]) -> Result<Vec<Axes>, String> {
        let same = |axes: Axes| Ok(vec![axes; cvs.len()]);
        match mode {
            Mode::Xyz | Mode::Project => same(WORLD),
            Mode::View => same(self.directions_of_view()?),
            Mode::Parallel => {
                let active = cvs.iter().rfind(|cv| cv.is_picked());
                let active = active.cloned().into_iter().collect::<Vec<_>>();
                let axes = self.surface_axes(&active)?;
                same(axes.first().copied().unwrap_or(WORLD))
            }
            Mode::Nuv => self.surface_axes(cvs),
            Mode::Slide => {
                let axes = self.surface_axes(cvs)?.into_iter();
                // The first number is for U, and the surface takes the normal away.
                Ok(axes.map(|[normal, u, v]| [u, v, normal]).collect())
            }
        }
    }

    fn directions_of_view(&self) -> Result<Axes, String> {
        let camera = &self.current_camera;
        let axes = view_axes(camera.eye, camera.target, camera.up);
        axes.ok_or_else(|| format!("{NAME}: the camera has no direction"))
    }

    /// The normal, U and V at each CV. The CVs of one surface come after each other, thus each
    /// surface is read only one time.
    fn surface_axes(&mut self, cvs: &[MovingCv]) -> Result<Vec<Axes>, String> {
        let mut known: Vec<([String; 2], BSplineSurfaceDef)> = Vec::new();
        let mut found = Vec::with_capacity(cvs.len());
        for cv in cvs {
            let owner = cv.owner().map(str::to_owned);
            if !known.iter().any(|(it, _)| *it == owner) {
                let surface = self.surface_of(cv)?;
                known.push((owner.clone(), surface));
            }
            let surface = known.iter().find(|(it, _)| *it == owner);
            let (_, surface) = surface.ok_or("expected the surface of the CV")?;
            found.push(self.axes_at(surface, &cv.item)?);
        }
        Ok(found)
    }

    fn axes_at(&self, surface: &BSplineSurfaceDef, item: &str) -> Result<Axes, String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let part = part.ok_or_else(|| format!("{NAME}: expected an open part"))?;
        let cell = cv_parts(item).map(|(_, cell)| cell.map(|at| at as usize));
        let cell = cell.ok_or_else(|| format!("{item}: expected a CV"))?;
        let [u, v, normal] = part.document().cv_directions(surface, cell)?;
        Ok([normal, u, v])
    }

    fn body_with(&mut self, key: &str) -> Result<BodyInfo, String> {
        let mut bodies = self.shown_bodies()?.into_iter();
        let body = bodies.find(|body| body.key == key);
        body.ok_or_else(|| format!("{NAME}: expected a visible body, got {key:?}"))
    }

    fn surface_of(&mut self, cv: &MovingCv) -> Result<BSplineSurfaceDef, String> {
        let [body, face] = cv.owner();
        let body = self.body_with(body)?;
        let surface = self.read_face(&body, face)?.surface.b_spline;
        let surface = surface.ok_or_else(|| format!("{NAME}: {face}: expected a surface"))?;
        Ok(*surface)
    }

    /// The nearest place on the surface of each CV, in mm.
    fn back_on_surfaces(
        &mut self,
        cvs: &[MovingCv],
        targets: &[Place],
    ) -> Result<Vec<Place>, String> {
        let mut found = Vec::with_capacity(targets.len());
        for (cv, target) in cvs.iter().zip(targets) {
            let near = cm(*target).to_vec();
            let near = self.evaluate_face(cv.owner(), FACE_EVAL_CLOSEST_POINT, near)?;
            let uv = near.u_vs.unwrap_or_default();
            let point = self.evaluate_face(cv.owner(), FACE_EVAL_POINT_AT_PARAM, uv)?;
            let point = triples(point.points).first().copied();
            let point = point.ok_or_else(|| format!("{NAME}: no place on the surface"))?;
            found.push(mm(point));
        }
        Ok(found)
    }

    /// Put each picked CV on the clicked face, along the view. A CV that has no place there stays.
    pub(super) fn project_cvs(&mut self, face: &ViewportPickedEvent) -> Result<(), String> {
        let cvs = self.picked_points()?;
        let found = self.places_on(face, &cvs)?;
        let missed = found.iter().filter(|place| place.is_none()).count();
        let targets = cvs.iter().zip(found);
        let targets: Vec<Place> = targets.map(|(cv, to)| to.unwrap_or(cv.at)).collect();
        self.put_cvs(&cvs, &targets)?;
        if missed > 0 {
            let all = cvs.len();
            self.status_message =
                format!("{NAME}: {missed} of {all} CVs are not over the surface, and did not move");
        }
        Ok(())
    }

    /// The nearest place in mm on the face, before or behind each CV as the user sees it.
    fn places_on(
        &mut self,
        face: &ViewportPickedEvent,
        cvs: &[MovingCv],
    ) -> Result<Vec<Option<Place>>, String> {
        let body = self.body_with(&face.body_key)?.index;
        let [_, _, toward] = self.directions_of_view()?;
        let mut found = Vec::with_capacity(cvs.len());
        for cv in cvs {
            let mut hits = Vec::new();
            for way in [toward, toward.map(|part| -part)] {
                hits.extend(self.hits_on(body, &face.face_key, [cm(cv.at), way])?);
            }
            found.push(nearest(cv.at, hits.into_iter().map(mm)));
        }
        Ok(found)
    }

    fn hits_on(
        &mut self,
        body_index: i64,
        face: &str,
        [origin, direction]: [Place; 2],
    ) -> Result<Vec<Place>, String> {
        let args = FindUsingRayArgs {
            body_index,
            origin: Some(origin.to_vec()),
            direction: Some(direction.to_vec()),
            ..Default::default()
        };
        let found: FindUsingRayResult = self.read_reply(METHOD_BODY_FIND_USING_RAY, &args)?;
        let hits = found.hits.unwrap_or_default().into_iter();
        let hits = hits.filter(|hit| hit.key == face);
        Ok(hits.flat_map(|hit| triples(hit.point)).collect())
    }

    /// Without a change there is no new feature.
    fn put_cvs(&mut self, cvs: &[MovingCv], targets: &[Place]) -> Result<(), String> {
        let moved = cvs.iter().zip(targets).filter(|(cv, to)| cv.at != **to);
        let count = moved.filter(|(cv, _)| cv.is_picked()).count();
        if count > 0 {
            self.sculpt_picked(NAME, WORLD_FRAME, steps_to(cvs, targets))?;
        }
        self.status_message = format!("{NAME}: {count} moved");
        Ok(())
    }
}

/// An absolute movement in the axes of the part is the place of the centroid. All other numbers are
/// from the present place.
fn steps_to_place(choices: &Choices, picked: &[MovingCv], values: [f64; 3]) -> [f64; 3] {
    match (choices.mode, choices.transform) {
        (Mode::Xyz, Transform::Move) => Vec3::sub(values, centroid(&places(picked))),
        _ => values,
    }
}

/// The CV `item` with its share of the movement; `None` outside the radius around the picked CVs of
/// its surface.
fn follower(picked: &[MovingCv], item: String, at: Place, radius: f64) -> Option<MovingCv> {
    let mut cv = MovingCv {
        item,
        at,
        share: 0.0,
    };
    let own = picked.iter().filter(|it| it.owner() == cv.owner());
    let gap = own
        .map(|it| Vec3::dist(it.at, at))
        .fold(f64::INFINITY, f64::min);
    cv.share = share(gap, radius);
    (cv.share > 0.0).then_some(cv)
}

fn places(cvs: &[MovingCv]) -> Vec<Place> {
    cvs.iter().map(|cv| cv.at).collect()
}
