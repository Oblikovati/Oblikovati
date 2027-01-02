// SPDX-License-Identifier: GPL-2.0-only
//! Where a click of a construction tool is on the objects, in the active plane or in the view.

use super::{
    Creation, Tool,
    frames::{self, Frame, Place},
    plane_request,
};
use crate::runtime::{
    DesktopRuntime,
    shell_actions::{file_tools::view_directions, requests::WireRequest},
};
use oblikovati_api::wire::{
    BodyEdgeEvaluateArgs, BodyEdgeEvaluateResult, BodyEdgeGeometryArgs, BodyEdgeGeometryResult,
    EDGE_EVAL_POINT, FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM, FACE_EVAL_TANGENTS,
    METHOD_BODY_EDGE_EVALUATE, METHOD_BODY_EDGE_GEOMETRY, ViewportPickedEvent,
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::DocumentFiles;

/// The number of parts of a curve between its samples.
const PARTS: usize = 64;
const NO_TANGENT: &str = "the surface has no tangent plane there, pick elsewhere";

/// An edge, with the key of its body, and samples on it at their parameters.
struct SampledEdge {
    keys: [String; 2],
    parameters: Vec<f64>,
    places: Vec<Place>,
}

fn triples(values: Option<Vec<f64>>) -> Vec<Place> {
    let values = values.unwrap_or_default();
    values.as_chunks::<3>().0.to_vec()
}

fn first(values: Option<Vec<f64>>) -> Option<Place> {
    triples(values).first().copied()
}

/// The part of the way from `start` to `end` that is nearest to `pixel`, and its distance squared.
fn nearest_part(pixel: [i32; 2], [start, end]: [[i32; 2]; 2]) -> (f64, f64) {
    let flat = |at: [i32; 2]| [f64::from(at[0]), f64::from(at[1]), 0.0];
    let [pixel, start, end] = [pixel, start, end].map(flat);
    let along = Vec3::sub(end, start);
    let length = Vec3::norm_sq(along);
    let part = Vec3::dot(Vec3::sub(pixel, start), along) / length.max(f64::MIN_POSITIVE);
    let part = part.clamp(0.0, 1.0);
    (part, Vec3::dist_sq(pixel, Vec3::lerp(start, end, part)))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn view_directions(&self) -> Result<[Place; 2], String> {
        view_directions(self.workspace.camera())
    }

    /// Give a click to the running construction tool.
    pub(in crate::runtime) fn try_route_construction_click(&mut self, pixel: [i32; 2]) -> bool {
        let front = self.workspace.active_document_id();
        let Some((tool, document)) = self.frame.construction_tool.run else {
            return false;
        };
        if Some(document) != front || self.view_is_covered(pixel) {
            return false;
        }
        if let Err(reason) = self.click_construction(tool, pixel) {
            self.status_message = format!("{}: {reason}", tool.name);
        }
        true
    }

    fn click_construction(&mut self, tool: &Tool, pixel: [i32; 2]) -> Result<(), String> {
        let creation = self.frame.construction_tool.creation;
        let place = match creation {
            Creation::Slice if tool.makes_plane => {
                self.frame.construction_tool.pressed = Some(pixel);
                return Ok(());
            }
            Creation::Geometry if tool.makes_plane => {
                let frame = self.frame_of_item(pixel)?;
                return self.place_construction(&plane_request(creation, frame)?);
            }
            Creation::View if tool.makes_plane => match self.place_on_object(pixel)? {
                Some(place) => place,
                None => self.place_in_view(pixel)?,
            },
            _ => self.place_of_click(pixel)?,
        };
        self.take_place(place)
    }

    /// The release of the button ends the line of a slice.
    pub(in crate::runtime) fn release_construction(&mut self, pixel: [i32; 2]) {
        let Some(pressed) = self.frame.construction_tool.pressed.take() else {
            return;
        };
        let made = self.make_slice([pressed, pixel]);
        if let Err(reason) = made {
            self.status_message = reason;
        }
    }

    fn make_slice(&mut self, [start, end]: [[i32; 2]; 2]) -> Result<(), String> {
        let line = [self.place_in_view(start)?, self.place_in_view(end)?];
        let request = self.slice_request(line)?;
        self.place_construction(&request)
    }

    pub(super) fn slice_request(&mut self, line: [Place; 2]) -> Result<WireRequest, String> {
        let [right, _] = self.view_directions()?;
        let camera = self.workspace.camera();
        let view = match camera.orthographic {
            true => Vec3::sub(camera.target, camera.eye),
            false => Vec3::sub(line[0], camera.eye),
        };
        let frame = frames::of_slice(line, right, view);
        let frame = frame.ok_or("the line goes along the view, turn the view")?;
        plane_request(Creation::Slice, frame)
    }

    /// The place on an object, else the place in the active plane.
    fn place_of_click(&mut self, pixel: [i32; 2]) -> Result<Place, String> {
        match self.place_on_object(pixel)? {
            Some(place) => Ok(place),
            None => self.place_in_working_plane(pixel),
        }
    }

    fn place_on_object(&mut self, pixel: [i32; 2]) -> Result<Option<Place>, String> {
        if let Some(hit) = self.pick_surface_at(pixel)? {
            return Ok(Some(hit.point));
        }
        match self.edge_at(pixel)? {
            Some(edge) => self.place_on_edge(&edge, pixel).map(Some),
            None => Ok(None),
        }
    }

    /// The plane through the target of the camera that is parallel to the screen.
    fn place_in_view(&self, pixel: [i32; 2]) -> Result<Place, String> {
        let camera = self.workspace.camera();
        self.place_in_plane(pixel, [camera.target, Vec3::sub(camera.target, camera.eye)])
    }

    /// The plane that an object gives. An edge is before its surface, and a surface is before a
    /// plane, because a plane also covers the objects behind it.
    fn frame_of_item(&mut self, pixel: [i32; 2]) -> Result<Frame, String> {
        if let Some(edge) = self.edge_at(pixel)? {
            let poles = self.poles_of_edge(&edge)?;
            return frames::of_curve(&edge.places, &poles);
        }
        if let Some(hit) = self.pick_surface_at(pixel)? {
            return self.tangent_plane(&hit);
        }
        let plane = self.item_at(SelectorKind::WorkPlane, pixel)?;
        let plane = plane.and_then(|item| self.plane_of(&item));
        let plane = plane.ok_or(Creation::Geometry.prompt(0))?;
        let plane = self.plane_axes(&plane)?;
        Ok([plane.origin, plane.x_axis, plane.y_axis])
    }

    fn tangent_plane(&mut self, hit: &ViewportPickedEvent) -> Result<Frame, String> {
        let face = [hit.body_key.as_str(), &hit.face_key];
        let nearest = self.evaluate_face(face, FACE_EVAL_CLOSEST_POINT, hit.point.to_vec())?;
        let at = nearest.u_vs.unwrap_or_default();
        let normal = self.evaluate_face(face, FACE_EVAL_NORMAL_AT_PARAM, at.clone())?;
        let along = self.evaluate_face(face, FACE_EVAL_TANGENTS, at)?;
        let directions = first(normal.normals).zip(first(along.u_tangents));
        let frame = directions.and_then(|(z, u)| frames::of_surface(hit.point, z, u));
        frame.ok_or_else(|| NO_TANGENT.into())
    }

    fn edge_at(&mut self, pixel: [i32; 2]) -> Result<Option<SampledEdge>, String> {
        let item = self.item_at(SelectorKind::Edge, pixel)?;
        let Some(key) = item.and_then(|item| Some(item.strip_prefix("edge:")?.to_owned())) else {
            return Ok(None);
        };
        let bodies = self.listed_bodies()?.into_iter();
        let mut owners = bodies.filter(|body| body.edge_keys.iter().flatten().any(|it| *it == key));
        let owner = owners.next();
        let owner = owner.ok_or_else(|| format!("{key}: expected an edge of a body"))?;
        self.sampled_edge([owner.key, key]).map(Some)
    }

    fn sampled_edge(&mut self, keys: [String; 2]) -> Result<SampledEdge, String> {
        let [start, end] = self.evaluate_edge(&keys, Vec::new())?.param_range;
        let step = (end - start) / PARTS as f64;
        let parameters: Vec<f64> = (0..=PARTS).map(|at| start + step * at as f64).collect();
        let found = self.evaluate_edge(&keys, parameters.clone())?;
        Ok(SampledEdge {
            keys,
            parameters,
            places: triples(found.points),
        })
    }

    fn evaluate_edge(
        &mut self,
        [body, edge]: &[String; 2],
        parameters: Vec<f64>,
    ) -> Result<BodyEdgeEvaluateResult, String> {
        let args = BodyEdgeEvaluateArgs {
            body_key: body.clone(),
            edge_key: edge.clone(),
            mode: EDGE_EVAL_POINT.into(),
            inputs: Some(parameters),
            ..Default::default()
        };
        self.read_reply(METHOD_BODY_EDGE_EVALUATE, &args)
    }

    fn poles_of_edge(&mut self, edge: &SampledEdge) -> Result<Vec<Place>, String> {
        let [body_key, edge_key] = edge.keys.clone();
        let args = BodyEdgeGeometryArgs {
            body_key,
            edge_key,
            as_nurbs: true,
            ..Default::default()
        };
        let read: BodyEdgeGeometryResult = self.read_reply(METHOD_BODY_EDGE_GEOMETRY, &args)?;
        let curve = read.curve.b_spline.ok_or("expected a curve with poles")?;
        let poles = curve.poles.into_iter().flatten();
        Ok(poles.map(|pole| [pole.x, pole.y, pole.z]).collect())
    }

    /// The samples give the parameter at the cursor, and the curve gives the place there.
    fn place_on_edge(&mut self, edge: &SampledEdge, pixel: [i32; 2]) -> Result<Place, String> {
        let pixels = edge.places.iter().map(|at| self.badge_pixel(*at));
        let pixels: Vec<Option<[i32; 2]>> = pixels.collect();
        let parts = pixels.array_windows().zip(edge.parameters.array_windows());
        let parts = parts.filter_map(|([from, to], [start, end])| {
            let (part, distance) = nearest_part(pixel, [(*from)?, (*to)?]);
            Some((distance, start + (end - start) * part))
        });
        let nearest = parts.min_by(|a, b| a.0.total_cmp(&b.0));
        let (_, parameter) = nearest.ok_or("the curve is behind the camera")?;
        let found = self.evaluate_edge(&edge.keys, vec![parameter])?;
        first(found.points).ok_or_else(|| "expected a place on the curve".into())
    }
}

#[cfg(test)]
#[path = "places_tests.rs"]
mod tests;
