// SPDX-License-Identifier: GPL-2.0-only
//! The control vertices of the visible surfaces and curves of the part (#4405).

use super::{
    BodyKind,
    cv_net::{Cell, CvNet, Place},
};
use crate::runtime::{DesktopRuntime, body_flags::BodyFlag};
use oblikovati_api::{
    types::{BSplineCurveDef, BSplineSurfaceDef, Point},
    wire::{
        BodyEdgeGeometryArgs, BodyEdgeGeometryResult, BodyFaceGeometryArgs, BodyFaceGeometryResult,
        BodyInfo, METHOD_BODY_EDGE_GEOMETRY, METHOD_BODY_FACE_GEOMETRY,
    },
};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;
use std::{collections::BTreeSet, sync::Arc};

/// The nets of one state of the document, because each net is a conversion to a NURBS surface.
#[derive(Default)]
pub(super) struct KnownNets {
    state: Option<(DocumentId, u64)>,
    nets: Arc<[CvNet]>,
}

/// How a selection of CVs changes, such as [`CvNet::grown`].
type Regroup = fn(&CvNet, &BTreeSet<Cell>) -> BTreeSet<Cell>;

fn places(poles: Option<Vec<Point>>) -> Vec<Place> {
    let poles = poles.unwrap_or_default().into_iter();
    poles.map(|pole| [pole.x, pole.y, pole.z]).collect()
}

fn surface_net(owner: [String; 2], surface: BSplineSurfaceDef) -> Option<CvNet> {
    let size = [surface.poles_u, surface.poles_v].map(|count| usize::try_from(count).unwrap_or(0));
    CvNet::new(owner, size, places(surface.poles))
}

/// A curve goes along the first direction, as the arrow keys do.
fn curve_net(owner: [String; 2], curve: BSplineCurveDef) -> Option<CvNet> {
    let places = places(curve.poles);
    CvNet::new(owner, [places.len(), 1], places)
}

/// The nets of the bodies `keys`, or all nets.
fn nets_of<'a>(
    nets: &'a [CvNet],
    keys: &'a Option<BTreeSet<String>>,
) -> impl Iterator<Item = &'a CvNet> {
    let is_wanted = |net: &&CvNet| keys.as_ref().is_none_or(|keys| keys.contains(net.body()));
    nets.iter().filter(is_wanted)
}

/// The CVs of `net` that are in `vertices`, changed by `rule`.
fn regrouped(net: &CvNet, vertices: &[String], rule: Regroup) -> BTreeSet<String> {
    let cells = vertices.iter().filter_map(|item| net.cell_of(item));
    let changed = rule(net, &cells.collect()).into_iter();
    changed.map(|cell| net.item(cell)).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The nets of all visible NURBS objects. A subdivision body has edges and faces, not a net.
    pub(super) fn cv_nets(&mut self) -> Result<Arc<[CvNet]>, String> {
        let document = self.workspace.active_document();
        let state = document.map(|document| (document.id(), document.generation()));
        if self.frame.pick_tools.nets.state != state {
            let nets = self.read_cv_nets()?.into();
            self.frame.pick_tools.nets = KnownNets { state, nets };
        }
        Ok(self.frame.pick_tools.nets.nets.clone())
    }

    fn read_cv_nets(&mut self) -> Result<Vec<CvNet>, String> {
        let subdivisions = self.subdivision_features()?;
        let mut nets = Vec::new();
        for body in self.bodies_of(BodyKind::Normal)? {
            if subdivisions.contains(&body.feature_id) {
                continue;
            }
            for face in body.face_keys.iter().flatten() {
                nets.extend(self.face_net(&body, face)?);
            }
            // The edges of a surface are not objects with CVs of their own.
            let is_curve = body.face_keys.is_none();
            for edge in body.edge_keys.iter().flatten().filter(|_| is_curve) {
                nets.extend(self.edge_net(&body, edge)?);
            }
        }
        Ok(nets)
    }

    fn face_net(&mut self, body: &BodyInfo, face: &str) -> Result<Option<CvNet>, String> {
        let args = BodyFaceGeometryArgs {
            body_key: body.key.clone(),
            face_key: face.to_owned(),
            as_nurbs: true,
            ..Default::default()
        };
        let read: BodyFaceGeometryResult = self.read_reply(METHOD_BODY_FACE_GEOMETRY, &args)?;
        let owner = [body.key.clone(), face.to_owned()];
        Ok(read
            .surface
            .b_spline
            .and_then(|surface| surface_net(owner, *surface)))
    }

    fn edge_net(&mut self, body: &BodyInfo, edge: &str) -> Result<Option<CvNet>, String> {
        let args = BodyEdgeGeometryArgs {
            body_key: body.key.clone(),
            edge_key: edge.to_owned(),
            as_nurbs: true,
            ..Default::default()
        };
        let read: BodyEdgeGeometryResult = self.read_reply(METHOD_BODY_EDGE_GEOMETRY, &args)?;
        let owner = [body.key.clone(), edge.to_owned()];
        Ok(read
            .curve
            .b_spline
            .and_then(|curve| curve_net(owner, *curve)))
    }

    /// Where a control vertex is; it must be on an object that is visible.
    pub(in crate::runtime) fn vertex_place(&mut self, item: &str) -> Result<Place, String> {
        let nets = self.cv_nets()?;
        let mut found = nets
            .iter()
            .filter_map(|net| Some(net.place(net.cell_of(item)?)));
        found
            .next()
            .ok_or_else(|| format!("{item}: expected a control vertex of a visible object"))
    }

    /// Change the picked CVs of each net by `rule`. Each other picked item stays.
    pub(super) fn regroup_vertices(&mut self, rule: Regroup) -> Result<(), String> {
        let selected = self.selected_model_items().to_vec();
        let (vertices, mut items): (Vec<_>, Vec<_>) = selected
            .into_iter()
            .partition(|item| super::cv_net::is_cv(item));
        if vertices.is_empty() {
            return Err("Expected a picked CV, got none".into());
        }
        for net in self.cv_nets()?.iter() {
            items.extend(regrouped(net, &vertices, rule));
        }
        self.show_picked(items);
        Ok(())
    }

    /// The bodies with hulls and the bodies with CVs in the view; `None` for all bodies, because a
    /// tool for CVs needs them.
    fn bodies_with_nets(&mut self) -> Result<[Option<BTreeSet<String>>; 2], String> {
        if self.shows_hulls() {
            return Ok([None, None]);
        }
        let hulls = self.flagged_bodies(BodyFlag::Hulls)?;
        let vertices = self.flagged_bodies(BodyFlag::ControlVertices)?;
        Ok([Some(hulls), Some(vertices)])
    }

    /// The hull lines and the CVs that the view shows, as lines in the model.
    pub(in crate::runtime) fn shown_hulls(&mut self) -> Result<[Vec<[Place; 2]>; 2], String> {
        let [hulls, vertices] = self.bodies_with_nets()?;
        let is_none =
            |keys: &Option<BTreeSet<String>>| keys.as_ref().is_some_and(BTreeSet::is_empty);
        if is_none(&hulls) && is_none(&vertices) {
            return Ok([Vec::new(), Vec::new()]);
        }
        let nets = self.cv_nets()?;
        let lines = nets_of(&nets, &hulls).flat_map(|net| {
            let segments = net.segments().into_iter();
            segments.map(|(ends, _)| ends.map(|cell| net.place(cell)))
        });
        let dots = nets_of(&nets, &vertices).flat_map(|net| {
            let cells = net.cells().into_iter();
            cells.map(|cell| [net.place(cell); 2])
        });
        Ok([lines.collect(), dots.collect()])
    }

    pub(in crate::runtime) fn shows_hulls(&self) -> bool {
        matches!(
            self.frame.pick_tools.takes(),
            Some(super::Takes::Vertices(_))
        )
    }
}
