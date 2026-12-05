// SPDX-License-Identifier: GPL-2.0-only
use martensite_tkernel::standard::Handle;
use martensite_tkservice::graphic3d::*;
use oblikovati_model::sketch::SketchPlane;
pub(super) fn polylines<P: AsRef<[[f64; 2]]>>(
    plane: SketchPlane,
    paths: &[P],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let bounds = i32::try_from(paths.len())
        .map_err(|_| format!("sketch paths {}: expected an i32 count", paths.len()))?;
    let count = paths
        .iter()
        .try_fold(0i32, |total, path| {
            let count = i32::try_from(path.as_ref().len()).ok()?;
            total.checked_add(count)
        })
        .ok_or("sketch paths exceed the total i32 vertex limit")?;
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(
            Graphic3dTypeOfPrimitiveArray::Polylines,
            count,
            bounds,
            0,
            0,
        )
        .map_err(|cause| cause.to_string())?,
    );
    for path in paths {
        append_path(&vertices, plane, path.as_ref())?;
    }
    Ok(vertices)
}

fn append_path(
    vertices: &Graphic3dArrayOfPrimitives,
    plane: SketchPlane,
    points: &[[f64; 2]],
) -> Result<(), String> {
    vertices
        .add_bound(points.len() as i32)
        .map_err(|cause| cause.to_string())?;
    for &point in points {
        let [x, y, z] = render_position(plane, point)?;
        vertices
            .add_vertex_f64(x, y, z)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

pub(super) fn polylines_3d<P: AsRef<[[f64; 3]]>>(
    paths: &[P],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let bounds = i32::try_from(paths.len())
        .map_err(|_| format!("sketch paths {}: expected an i32 count", paths.len()))?;
    let count = paths
        .iter()
        .try_fold(0i32, |total, path| {
            let count = i32::try_from(path.as_ref().len()).ok()?;
            total.checked_add(count)
        })
        .ok_or("sketch paths exceed the total i32 vertex limit")?;
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(
            Graphic3dTypeOfPrimitiveArray::Polylines,
            count,
            bounds,
            0,
            0,
        )
        .map_err(|cause| cause.to_string())?,
    );
    for path in paths {
        let points = path.as_ref();
        vertices
            .add_bound(points.len() as i32)
            .map_err(|cause| cause.to_string())?;
        for &[x, y, z] in points {
            if [x, y, z].iter().any(|value| !(*value as f32).is_finite()) {
                return Err(format!(
                    "wrapped sketch position [{x}, {y}, {z}]: expected finite f32 render coordinates"
                ));
            }
            vertices
                .add_vertex_f64(x, y, z)
                .map_err(|cause| cause.to_string())?;
        }
    }
    Ok(vertices)
}

pub(super) fn point_3d(position: [f64; 3]) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    if position.iter().any(|value| !(*value as f32).is_finite()) {
        return Err(format!(
            "wrapped sketch point {position:?}: expected finite f32 render coordinates"
        ));
    }
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(Graphic3dTypeOfPrimitiveArray::Points, 1, 0, 0, 0)
            .map_err(|cause| cause.to_string())?,
    );
    vertices
        .add_vertex_f64(position[0], position[1], position[2])
        .map_err(|cause| cause.to_string())?;
    Ok(vertices)
}

pub(super) fn wrapped_display_point(
    cyl: oblikovati_martensite::WrappedCylinderSupportInfo,
    point: [f64; 2],
) -> [f64; 3] {
    let (pt, normal) = cyl.evaluate_developed(point[0], point[1]);
    let lift = (cyl.radius * 1e-3).clamp(1e-4, 5e-2);
    [
        pt[0] + normal[0] * lift,
        pt[1] + normal[1] * lift,
        pt[2] + normal[2] * lift,
    ]
}

pub(super) fn wrapped_display_polyline(
    cyl: oblikovati_martensite::WrappedCylinderSupportInfo,
    points: &[[f64; 2]],
) -> Vec<[f64; 3]> {
    if points.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(points.len());
    out.push(wrapped_display_point(cyl, points[0]));
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let d_angle = ((b[0] - a[0]) / cyl.radius.max(1e-6)).abs();
        let steps = ((d_angle / 0.05).ceil() as usize).clamp(1, 64);
        for step in 1..=steps {
            let t = step as f64 / steps as f64;
            let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            out.push(wrapped_display_point(cyl, p));
        }
    }
    out
}

pub(super) fn render_position(plane: SketchPlane, point: [f64; 2]) -> Result<[f64; 3], String> {
    let position = plane.to_model(point).map_err(|cause| cause.to_string())?;
    if position.iter().any(|value| !(*value as f32).is_finite()) {
        return Err(format!(
            "preview position {position:?}: expected finite f32 render coordinates"
        ));
    }
    Ok(position)
}

pub(super) fn point(
    plane: SketchPlane,
    point: [f64; 2],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(Graphic3dTypeOfPrimitiveArray::Points, 1, 0, 0, 0)
            .map_err(|cause| cause.to_string())?,
    );
    let position = render_position(plane, point)?;
    vertices
        .add_vertex_f64(position[0], position[1], position[2])
        .map_err(|cause| cause.to_string())?;
    Ok(vertices)
}

pub(super) fn world_vertices(
    kind: Graphic3dTypeOfPrimitiveArray,
    positions: &[[f64; 3]],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let count = i32::try_from(positions.len())
        .map_err(|_| format!("world vertices {}: expected an i32 count", positions.len()))?;
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(kind, count, 0, 0, 0).map_err(|cause| cause.to_string())?,
    );
    for &position in positions {
        let [x, y, z] = renderable(position)?.map(f64::from);
        vertices
            .add_vertex_f64(x, y, z)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(vertices)
}

pub(super) fn renderable(position: [f64; 3]) -> Result<[f32; 3], String> {
    let render = position.map(|value| value as f32);
    if render.iter().any(|value| !value.is_finite()) {
        return Err(format!(
            "spatial position {position:?}: expected finite f32 render coordinates"
        ));
    }
    Ok(render)
}
