// SPDX-License-Identifier: GPL-2.0-only
//! The cuts of a drawing view on the B-rep: section planes and break-out pockets (#4427).

use super::{
    body_queries::collect_unique_shapes,
    overlap::{bounds, have_separate_bounds},
    prism::{DrawingProjectionFrame, snapshot::nearest_face_distance},
    rib::extrude_polygon,
};
use crate::tolerances::PLANARITY_SEW_TOL;
use martensite_tkbo::brep_algo_api::{BRepAlgoAPICommon, BRepAlgoAPICut};
use martensite_tkbrep::{brep::BRepTool, brep_adaptor::BRepAdaptorSurface, topods, topods::Shape};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};
use martensite_tkmath::{
    geom_abs::SurfaceType,
    gp::{Axis2, Direction3, Line3, Point3},
};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_foundation::PlanarWindow;

/// A pocket that a break-out makes: its outline on the view plane, and the height of its floor
/// toward the viewer. A pocket without a floor goes through all the material.
pub(crate) type Pocket = (PlanarWindow, Option<f64>);

/// The two ends of a leg, each with its position along the line and its height toward the viewer,
/// from the origin of the view. An open end goes on in its direction through all the material.
type Leg = ([[f64; 2]; 2], [bool; 2]);

/// The direction of a cutting line in the model, its legs, and the depth of the section behind
/// them. A leg with two different heights is oblique to the view.
pub(crate) type SectionLine = ([f64; 3], Vec<Leg>, Option<f64>);

/// The part of a cut plane that belongs to the cut.
enum CutArea {
    Plane,
    Window(PlanarWindow),
    Strip([f64; 3], [f64; 2]),
}

/// What stays of placed bodies after the cuts of a view.
pub(crate) struct ViewCut {
    pub remaining: Vec<Shape>,
    frame: DrawingProjectionFrame,
    /// The origin, the normal, and the area of each plane that the cuts made.
    planes: Vec<([f64; 3], [f64; 3], CutArea)>,
}

impl ViewCut {
    /// `frame.normal` points to the viewer.
    pub(crate) fn new(shapes: Vec<Shape>, frame: DrawingProjectionFrame) -> Self {
        Self {
            remaining: shapes,
            frame,
            planes: Vec::new(),
        }
    }

    /// Remove all material in front of each leg of the line, and all that is more than the depth
    /// behind it. Material beside the line stays.
    pub(crate) fn section(&mut self, (along, legs, depth): &SectionLine) -> Result<(), String> {
        let (center, reach) = center_and_reach(&self.remaining)?;
        let extent = self.along(center, *along);
        let [back, front] = height_range(&self.remaining, self.frame)?;
        for leg in legs {
            let ends = within(leg, [extent - reach, extent + reach]);
            let heights = ends.map(|[_, height]| height);
            let top = heights.into_iter().fold(front, f64::max) + reach;
            self.remove_beside(*along, ends, top)?;
            if let Some(depth) = depth {
                let floor = ends.map(|[position, height]| [position, height - depth]);
                let below = heights.into_iter().fold(back, f64::min) - depth - reach;
                self.remove_beside(*along, floor, below)?;
            }
            self.planes.push(self.plane_of(*along, ends)?);
        }
        self.require_material("section line", legs)
    }

    /// The plane through a leg, at a right angle to the parent view.
    fn plane_of(
        &self,
        along: [f64; 3],
        [start, end]: [[f64; 2]; 2],
    ) -> Result<([f64; 3], [f64; 3], CutArea), String> {
        let [run, rise] = [end[0] - start[0], end[1] - start[1]];
        let length = run.hypot(rise);
        if length <= PLANARITY_SEW_TOL {
            return Err(format!(
                "section leg {start:?}: expected a leg with a length"
            ));
        }
        let toward = self.frame.normal;
        let origin = self.beside(along, start);
        let normal = std::array::from_fn(|k| (run * toward[k] - rise * along[k]) / length);
        Ok((origin, normal, CutArea::Strip(along, [start[0], end[0]])))
    }

    /// The model point at a position along the line and a height toward the viewer.
    fn beside(&self, along: [f64; 3], [position, height]: [f64; 2]) -> [f64; 3] {
        let (origin, normal) = (self.frame.origin, self.frame.normal);
        std::array::from_fn(|k| origin[k] + position * along[k] + height * normal[k])
    }

    /// Remove the material between a leg and a height, in the direction of the view.
    fn remove_beside(
        &mut self,
        along: [f64; 3],
        [start, end]: [[f64; 2]; 2],
        height: f64,
    ) -> Result<(), String> {
        if self.remaining.is_empty() || end[0] - start[0] <= PLANARITY_SEW_TOL {
            return Ok(());
        }
        let (center, reach) = center_and_reach(&self.remaining)?;
        let across = cross(self.frame.normal, along);
        let side = self.along(center, across) - reach;
        let corners = [start, end, [end[0], height], [start[0], height]].map(|corner| {
            let at = self.beside(along, corner);
            std::array::from_fn(|k| at[k] + side * across[k])
        });
        let tool = extrude_polygon(&corners, across.map(|value| 2.0 * reach * value));
        let tool = tool.map_err(|cause| format!("section cut: {cause}"))?;
        self.cut_away(&tool, "section cut")
    }

    fn along(&self, point: [f64; 3], direction: [f64; 3]) -> f64 {
        dot(
            std::array::from_fn(|k| point[k] - self.frame.origin[k]),
            direction,
        )
    }

    /// Keep what is behind the plane. A plane beside the model is not a failure: its slice is
    /// empty.
    pub(crate) fn slice(&mut self, origin: [f64; 3]) -> Result<(), String> {
        let slab = slab_behind(&self.remaining, self.frame, origin)?;
        self.replace_each(|shape| {
            if have_separate_bounds(shape, &slab)? {
                return Ok(None);
            }
            let common = BRepAlgoAPICommon::from_shapes(shape, &slab)
                .map_err(|cause| format!("section cut: {cause}"))?;
            Ok(Some(common.shape().to_shape()))
        })?;
        self.planes
            .push((origin, self.frame.normal, CutArea::Plane));
        Ok(())
    }

    pub(crate) fn pocket(&mut self, (window, floor): Pocket) -> Result<(), String> {
        let tool = pocket_tool(&self.remaining, self.frame, window, floor)?;
        self.cut_away(&tool, "break-out cut")?;
        if let Some(height) = floor {
            let (at, normal) = (self.frame.origin, self.frame.normal);
            let origin = std::array::from_fn(|k| at[k] + height * normal[k]);
            self.planes.push((origin, normal, CutArea::Window(window)));
        }
        self.require_material("break-out", &window)
    }

    fn cut_away(&mut self, tool: &Shape, name: &str) -> Result<(), String> {
        self.replace_each(|shape| {
            if have_separate_bounds(shape, tool)? {
                return Ok(Some(shape.clone()));
            }
            let cut = BRepAlgoAPICut::from_shapes(shape, tool)
                .map_err(|cause| format!("{name}: {cause}"))?;
            Ok(Some(cut.shape().to_shape()))
        })
    }

    fn replace_each(
        &mut self,
        cut: impl Fn(&Shape) -> Result<Option<Shape>, String>,
    ) -> Result<(), String> {
        let mut kept = Vec::with_capacity(self.remaining.len());
        for shape in &self.remaining {
            let Some(result) = cut(shape)? else { continue };
            if !collect_unique_shapes(&result, ShapeEnum::Face, ShapeEnum::Shape)?.is_empty() {
                kept.push(result);
            }
        }
        self.remaining = kept;
        Ok(())
    }

    fn require_material(&self, cut: &str, at: &dyn std::fmt::Debug) -> Result<(), String> {
        if self.remaining.is_empty() {
            return Err(format!(
                "{cut} {at:?}: expected a cut that leaves material behind it"
            ));
        }
        Ok(())
    }

    /// The edges of the cut faces, body by body: an edge between two bodies is there two times.
    pub(crate) fn borders(&self) -> Result<Vec<Shape>, String> {
        let mut edges = Vec::new();
        for shape in &self.remaining {
            for face in collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)? {
                if self.is_cut_face(&face)? {
                    let own = collect_unique_shapes(&face, ShapeEnum::Edge, ShapeEnum::Shape)?;
                    edges.extend(own);
                }
            }
        }
        Ok(edges)
    }

    fn is_cut_face(&self, face: &Shape) -> Result<bool, String> {
        for (origin, normal, area) in &self.planes {
            if is_on_plane(face, *origin, *normal)? && self.is_in_area(face, area)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// A face of the model can be on the plane of a cut but outside the cut.
    fn is_in_area(&self, face: &Shape, area: &CutArea) -> Result<bool, String> {
        for vertex in collect_unique_shapes(face, ShapeEnum::Vertex, ShapeEnum::Shape)? {
            let vertex = topods::vertex(&vertex).map_err(|cause| cause.to_string())?;
            let at = BRepTool::pnt(&vertex).map_err(|cause| cause.to_string())?;
            if self.excess(area, [at.x(), at.y(), at.z()]) > PLANARITY_SEW_TOL {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// How far a point is outside the area of a cut.
    fn excess(&self, area: &CutArea, point: [f64; 3]) -> f64 {
        match area {
            CutArea::Plane => 0.0,
            CutArea::Window(window) => {
                let seen = on_view_plane(point, self.frame);
                let borders = window.borders();
                let excess = borders.iter().map(|border| border.excess(seen));
                excess.fold(0.0, f64::max)
            }
            CutArea::Strip(along, [from, to]) => {
                let position = self.along(point, *along);
                (from - position).max(position - to)
            }
        }
    }
}

/// The ends of a leg in a range of positions that contains all the material.
fn within(([start, end], open): &Leg, [low, high]: [f64; 2]) -> [[f64; 2]; 2] {
    let slope = (end[1] - start[1]) / (end[0] - start[0]);
    let at = |position: f64| [position, start[1] + (position - start[0]) * slope];
    let from = if open[0] { low } else { start[0].max(low) };
    let to = if open[1] { high } else { end[0].min(high) };
    [at(from), at(to)]
}

/// The coordinates of `point` on the plane of `frame`, which has unit axes at right angles.
pub(crate) fn on_view_plane(point: [f64; 3], frame: DrawingProjectionFrame) -> [f64; 2] {
    let offset = std::array::from_fn(|k| point[k] - frame.origin[k]);
    let up = cross(frame.normal, frame.x_direction);
    [dot(frame.x_direction, offset), dot(up, offset)]
}

/// A box that starts at the plane and is larger than the bodies in all other directions.
fn slab_behind(
    shapes: &[Shape],
    frame: DrawingProjectionFrame,
    origin: [f64; 3],
) -> Result<Shape, String> {
    let (center, reach) = center_and_reach(shapes)?;
    let away = frame.normal.map(|value| -value);
    let axes = axes_at(origin, away, frame.x_direction)?;
    let (x, y) = (axes.x_direction(), axes.y_direction());
    let (x, y) = ([x.x(), x.y(), x.z()], [y.x(), y.y(), y.z()]);
    let offset = std::array::from_fn(|k| center[k] - origin[k]);
    let corner = std::array::from_fn(|k| {
        origin[k] + (dot(offset, x) - reach) * x[k] + (dot(offset, y) - reach) * y[k]
    });
    let thickness = dot(offset, away).abs() + reach;
    let axes = axes_at(corner, away, frame.x_direction)?;
    solid_box(axes, [2.0 * reach, 2.0 * reach, thickness])
}

/// The prism above the floor, through all the material toward the viewer.
fn pocket_tool(
    shapes: &[Shape],
    frame: DrawingProjectionFrame,
    window: PlanarWindow,
    floor: Option<f64>,
) -> Result<Shape, String> {
    let [back, front] = height_range(shapes, frame)?;
    let bottom = floor.unwrap_or(back);
    let height = front - bottom;
    if height <= PLANARITY_SEW_TOL {
        return Err(format!(
            "break-out floor at {bottom} cm: expected a floor below the front of the model"
        ));
    }
    window_prism(frame, window, [bottom, height])
}

/// The prism of `height` over the window, from the level `bottom`.
fn window_prism(
    frame: DrawingProjectionFrame,
    window: PlanarWindow,
    [bottom, height]: [f64; 2],
) -> Result<Shape, String> {
    match window {
        PlanarWindow::Rectangle { min, max } => {
            let axes = window_axes(frame, min, bottom)?;
            solid_box(axes, [max[0] - min[0], max[1] - min[1], height])
        }
        PlanarWindow::Disc { center, radius } => {
            let axes = window_axes(frame, center, bottom)?;
            BRepPrimAPIMakeCylinder::with_axes(axes, radius, height)
                .shape()
                .cloned()
                .map_err(|cause| format!("break-out of radius {radius} cm: {cause}"))
        }
    }
}

fn window_axes(
    frame: DrawingProjectionFrame,
    [x, y]: [f64; 2],
    bottom: f64,
) -> Result<Axis2, String> {
    axes_at(
        model_point(frame, [x, y, bottom]),
        frame.normal,
        frame.x_direction,
    )
}

fn solid_box(axes: Axis2, [x, y, z]: [f64; 3]) -> Result<Shape, String> {
    BRepPrimAPIMakeBox::with_axes(axes, x, y, z)
        .shape()
        .cloned()
        .map_err(|cause| format!("view cut of {x} x {y} x {z} cm: {cause}"))
}

/// The model point at a position on the view plane and a height toward the viewer.
fn model_point(frame: DrawingProjectionFrame, [x, y, height]: [f64; 3]) -> [f64; 3] {
    let up = cross(frame.normal, frame.x_direction);
    std::array::from_fn(|k| {
        frame.origin[k] + x * frame.x_direction[k] + y * up[k] + height * frame.normal[k]
    })
}

/// Two heights with all the material between them.
fn height_range(shapes: &[Shape], frame: DrawingProjectionFrame) -> Result<[f64; 2], String> {
    let (center, reach) = center_and_reach(shapes)?;
    let offset = std::array::from_fn(|k| center[k] - frame.origin[k]);
    let middle = dot(offset, frame.normal);
    Ok([middle - reach, middle + reach])
}

/// The height, toward the viewer, of the first material at a point of the view plane.
pub(crate) fn front_height(
    shapes: &[Shape],
    frame: DrawingProjectionFrame,
    [x, y]: [f64; 2],
) -> Result<Option<f64>, String> {
    let [_, front] = height_range(shapes, frame)?;
    let eye = model_point(frame, [x, y, front]);
    let [dx, dy, dz] = frame.normal.map(|value| -value);
    let toward = Direction3::new(dx, dy, dz).map_err(|cause| cause.to_string())?;
    let line = Line3::new(Point3::new(eye[0], eye[1], eye[2]), toward);
    let mut nearest: Option<f64> = None;
    for shape in shapes {
        let hit = nearest_face_distance(shape, &line).map_err(|cause| cause.to_string())?;
        nearest = [nearest, hit].into_iter().flatten().reduce(f64::min);
    }
    Ok(nearest.map(|distance| front - distance))
}

fn center_and_reach(shapes: &[Shape]) -> Result<([f64; 3], f64), String> {
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for shape in shapes {
        let found = bounds(shape)?.get().map_err(|cause| cause.to_string())?;
        for axis in 0..3 {
            low[axis] = low[axis].min(found[axis]);
            high[axis] = high[axis].max(found[axis + 3]);
        }
    }
    let size: [f64; 3] = std::array::from_fn(|axis| high[axis] - low[axis]);
    let diagonal = dot(size, size).sqrt();
    if !diagonal.is_finite() {
        return Err("section bodies 0: expected at least one body with an extent".into());
    }
    let center = std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis]));
    // A full diagonal from the centre is two times the need, thus no side of the slab touches.
    Ok((center, diagonal))
}

fn axes_at(origin: [f64; 3], z: [f64; 3], x: [f64; 3]) -> Result<Axis2, String> {
    let direction = |v: [f64; 3]| {
        Direction3::new(v[0], v[1], v[2])
            .map_err(|cause| format!("section axis {v:?}: expected a nonzero direction: {cause}"))
    };
    let at = Point3::new(origin[0], origin[1], origin[2]);
    Axis2::with_x_direction(at, direction(z)?, direction(x)?)
        .map_err(|cause| format!("section axes {z:?} and {x:?}: {cause}"))
}

fn is_on_plane(face: &Shape, origin: [f64; 3], normal: [f64; 3]) -> Result<bool, String> {
    let view = topods::face(face).map_err(|cause| cause.to_string())?;
    let surface = BRepAdaptorSurface::with_face(&view, true).map_err(|cause| cause.to_string())?;
    let kind = surface.get_type().map_err(|cause| cause.to_string())?;
    if kind != SurfaceType::Plane {
        return Ok(false);
    }
    let found = surface.plane().map_err(|cause| cause.to_string())?;
    let (at, own) = (found.location(), found.axis().direction());
    let own = [own.x(), own.y(), own.z()];
    let offset = [at.x(), at.y(), at.z()];
    let height = dot(std::array::from_fn(|k| offset[k] - origin[k]), normal);
    let across = cross(own, normal);
    Ok(height.abs() <= PLANARITY_SEW_TOL && dot(across, across).sqrt() <= PLANARITY_SEW_TOL)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
