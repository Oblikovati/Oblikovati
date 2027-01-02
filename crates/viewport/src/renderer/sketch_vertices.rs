// SPDX-License-Identifier: GPL-2.0-only
use crate::ViewportPlaneFrame;
use martensite_tkernel::standard::Handle;
use martensite_tkservice::graphic3d::*;

pub(super) fn polylines<P: AsRef<[[f64; 2]]>>(
    plane: ViewportPlaneFrame,
    paths: &[P],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let vertices = alloc_polylines(paths.len(), paths.iter().map(|p| p.as_ref().len()))?;
    for path in paths {
        append_path(&vertices, plane, path.as_ref())?;
    }
    Ok(vertices)
}

fn alloc_polylines(
    path_count: usize,
    mut lengths: impl Iterator<Item = usize>,
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let bounds = i32::try_from(path_count)
        .map_err(|_| format!("sketch paths {path_count}: expected an i32 count"))?;
    let count = lengths
        .try_fold(0i32, |total, len| {
            total.checked_add(i32::try_from(len).ok()?)
        })
        .ok_or("sketch paths exceed the total i32 vertex limit")?;
    let kind = Graphic3dTypeOfPrimitiveArray::Polylines;
    let array = Graphic3dArrayOfPrimitives::new(kind, count, bounds, 0, 0)
        .map_err(|cause| cause.to_string())?;
    Ok(Handle::new(array))
}

fn append_path(
    vertices: &Graphic3dArrayOfPrimitives,
    plane: ViewportPlaneFrame,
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
    let vertices = alloc_polylines(paths.len(), paths.iter().map(|p| p.as_ref().len()))?;
    for path in paths {
        append_path_3d(&vertices, path.as_ref())?;
    }
    Ok(vertices)
}

fn append_path_3d(
    vertices: &Graphic3dArrayOfPrimitives,
    points: &[[f64; 3]],
) -> Result<(), String> {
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
    Ok(())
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

pub(super) fn render_position(
    plane: ViewportPlaneFrame,
    point: [f64; 2],
) -> Result<[f64; 3], String> {
    let position = plane.to_model(point)?;
    if position.iter().any(|value| !(*value as f32).is_finite()) {
        return Err(format!(
            "preview position {position:?}: expected finite f32 render coordinates"
        ));
    }
    Ok(position)
}

pub(super) fn point(
    plane: ViewportPlaneFrame,
    point: [f64; 2],
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let vertices = Handle::new(
        Graphic3dArrayOfPrimitives::new(Graphic3dTypeOfPrimitiveArray::Points, 1, 0, 0, 0)
            .map_err(|cause| cause.to_string())?,
    );
    let [x, y, z] = render_position(plane, point)?;
    vertices
        .add_vertex_f64(x, y, z)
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
