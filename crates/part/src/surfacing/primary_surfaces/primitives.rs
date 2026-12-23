// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS surface primitives (`primitive_plane`, `primitive_cone`, `primitive_cube`,
//! `primitive_cylinder`, `primitive_sphere`, `primitive_torus`) matching `NURBS-API.md` (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{collocation_matrix, solve_linear_system},
    orthogonal_unit,
    revolve::revolve_nurbs_surface,
    vec_add, vec_cross, vec_norm, vec_normalize, vec_scale,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::curves::NurbsCurve3D;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// Construct an exact bilinear (`degree 1 x 1`) NURBS planar surface patch starting at `origin`
/// with direction vectors `u_vec` (length `width`) and `v_vec` (length `height`).
///
/// Example:
/// ```ignore
/// let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0)?;
/// ```ignore
pub fn primitive_plane(
    origin: [f64; 3],
    u_vec: [f64; 3],
    v_vec: [f64; 3],
    width: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "plane origin must be finite".into(),
        ));
    }
    if !width.is_finite() || width <= 0.0 || !height.is_finite() || height <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "plane width ({width}) and height ({height}) must be positive and finite"
        )));
    }
    let u_hat = vec_normalize(u_vec)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("plane u_vec must be non-zero".into()))?;
    let v_hat = vec_normalize(v_vec)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("plane v_vec must be non-zero".into()))?;
    if vec_norm(vec_cross(u_hat, v_hat)) < crate::tolerances::DIRECTION_TOL {
        return Err(PrimarySurfaceError::DegenerateGeometry(
            "plane u_vec and v_vec must not be collinear".into(),
        ));
    }

    let du = vec_scale(u_hat, width);
    let dv = vec_scale(v_hat, height);
    let p00 = origin;
    let p10 = vec_add(origin, du);
    let p01 = vec_add(origin, dv);
    let p11 = vec_add(p10, dv);

    NurbsSurfacePatch::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![vec![p00, p01], vec![p10, p11]],
        None,
    )
}

/// Construct an exact rational NURBS cylindrical surface (`degree 2 x 1`, `9 x 2` poles)
/// centered at `origin` along `axis` with `radius > 0` and `height > 0`.
///
/// Analytic surface area is `2 * pi * radius * height`.
///
/// Example:
/// ```ignore
/// let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 5.0)?;
/// ```ignore
pub fn primitive_cylinder(
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "cylinder origin must be finite".into(),
        ));
    }
    if !radius.is_finite() || radius <= 0.0 || !height.is_finite() || height <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cylinder radius ({radius}) and height ({height}) must be positive and finite"
        )));
    }
    let axis_hat = vec_normalize(axis).ok_or_else(|| {
        PrimarySurfaceError::InvalidInput("cylinder axis must be non-zero".into())
    })?;
    let radial_hat = orthogonal_unit(axis_hat);
    let p_start = vec_add(origin, vec_scale(radial_hat, radius));
    let p_end = vec_add(p_start, vec_scale(axis_hat, height));
    let generatrix = NurbsCurve3D::line(p_start, p_end);
    revolve_nurbs_surface(&generatrix, origin, axis_hat, TAU)
}

/// Construct an exact rational NURBS spherical surface (`degree 2 x 2`, `9 x 5` poles)
/// centered at `center` with `radius > 0`.
///
/// Analytic surface area is `4 * pi * radius^2`.
///
/// Example:
/// ```ignore
/// let sphere = primitive_sphere([0.0; 3], 3.0)?;
/// ```ignore
pub fn primitive_sphere(
    center: [f64; 3],
    radius: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if center.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "sphere center must be finite".into(),
        ));
    }
    if !radius.is_finite() || radius <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "sphere radius ({radius}) must be positive and finite"
        )));
    }
    let [cx, cy, cz] = center;
    let r = radius;
    // Exact rational quadratic semicircle meridian from south pole (0,0,-r) to north pole (0,0,+r).
    let meridian = NurbsCurve3D::from_explicit(
        2,
        vec![
            [cx, cy, cz - r],
            [cx + r, cy, cz - r],
            [cx + r, cy, cz],
            [cx + r, cy, cz + r],
            [cx, cy, cz + r],
        ],
        Some(vec![1.0, FRAC_1_SQRT_2, 1.0, FRAC_1_SQRT_2, 1.0]),
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
    )
    .map_err(PrimarySurfaceError::InvalidInput)?;
    revolve_nurbs_surface(&meridian, center, [0.0, 0.0, 1.0], TAU)
}

/// Construct an exact rational NURBS conical or frustum surface (`degree 2 x 1`, `9 x 2` poles)
/// centered at `origin` along `axis` with `bottom_radius >= 0`, `top_radius >= 0` (not both 0),
/// and `height > 0`.
///
/// Analytic lateral area is `pi * (bottom_radius + top_radius) * hypot(height, bottom_radius - top_radius)`.
pub fn primitive_cone(
    origin: [f64; 3],
    axis: [f64; 3],
    bottom_radius: f64,
    top_radius: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "cone origin must be finite".into(),
        ));
    }
    if !bottom_radius.is_finite()
        || bottom_radius < 0.0
        || !top_radius.is_finite()
        || top_radius < 0.0
        || (bottom_radius == 0.0 && top_radius == 0.0)
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cone bottom_radius ({bottom_radius}) and top_radius ({top_radius}) must be finite, non-negative, and not both zero"
        )));
    }
    if !height.is_finite() || height <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cone height ({height}) must be positive and finite"
        )));
    }
    let axis_hat = vec_normalize(axis)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("cone axis must be non-zero".into()))?;
    let radial_hat = orthogonal_unit(axis_hat);
    let p_bottom = vec_add(origin, vec_scale(radial_hat, bottom_radius));
    let p_top = vec_add(
        vec_add(origin, vec_scale(axis_hat, height)),
        vec_scale(radial_hat, top_radius),
    );
    let generatrix = NurbsCurve3D::line(p_bottom, p_top);
    revolve_nurbs_surface(&generatrix, origin, axis_hat, TAU)
}

/// Construct an exact rational NURBS toroidal surface (`degree 2 x 2`, `9 x 9` poles)
/// centered at `center` around `axis` with `major_radius > minor_radius > 0`.
///
/// Analytic surface area is `4 * pi^2 * major_radius * minor_radius`.
pub fn primitive_torus(
    center: [f64; 3],
    axis: [f64; 3],
    major_radius: f64,
    minor_radius: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if center.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "torus center must be finite".into(),
        ));
    }
    if !major_radius.is_finite()
        || major_radius <= 0.0
        || !minor_radius.is_finite()
        || minor_radius <= 0.0
        || minor_radius >= major_radius
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "torus major_radius ({major_radius}) and minor_radius ({minor_radius}) must be finite with major_radius > minor_radius > 0"
        )));
    }
    let axis_hat = vec_normalize(axis)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("torus axis must be non-zero".into()))?;
    let radial_hat = orthogonal_unit(axis_hat);
    let tube_center = vec_add(center, vec_scale(radial_hat, major_radius));
    let r = minor_radius;
    let pt = |dr: f64, da: f64| {
        vec_add(
            tube_center,
            vec_add(vec_scale(radial_hat, dr), vec_scale(axis_hat, da)),
        )
    };
    let w = FRAC_1_SQRT_2;
    let generatrix = NurbsCurve3D::from_explicit(
        2,
        vec![
            pt(r, 0.0),
            pt(r, r),
            pt(0.0, r),
            pt(-r, r),
            pt(-r, 0.0),
            pt(-r, -r),
            pt(0.0, -r),
            pt(r, -r),
            pt(r, 0.0),
        ],
        Some(vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0]),
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
    )
    .map_err(PrimarySurfaceError::InvalidInput)?;
    revolve_nurbs_surface(&generatrix, center, axis_hat, TAU)
}

/// Construct a 6-face closed NURBS box primitive starting at `origin = [x0, y0, z0]` with
/// positive extents `(size_x, size_y, size_z)` and outward-pointing face normals.
///
/// Analytic total surface area is `2 * (size_x * size_y + size_y * size_z + size_z * size_x)`.
///
/// Example:
/// ```ignore
/// let faces = primitive_cube([0.0; 3], 4.0, 3.0, 2.0)?;
/// assert_eq!(faces.len(), 6);
/// ```ignore
pub fn primitive_cube(
    origin: [f64; 3],
    size_x: f64,
    size_y: f64,
    size_z: f64,
) -> Result<Vec<NurbsSurfacePatch>, PrimarySurfaceError> {
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "cube origin must be finite".into(),
        ));
    }
    if !size_x.is_finite()
        || size_x <= 0.0
        || !size_y.is_finite()
        || size_y <= 0.0
        || !size_z.is_finite()
        || size_z <= 0.0
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cube sizes ({size_x}, {size_y}, {size_z}) must be positive and finite"
        )));
    }
    let [x0, y0, z0] = origin;
    Ok(vec![
        // Bottom (z = z0, outward normal -Z)
        primitive_plane(
            [x0, y0, z0],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            size_y,
            size_x,
        )?,
        // Top (z = z0 + size_z, outward normal +Z)
        primitive_plane(
            [x0, y0, z0 + size_z],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            size_x,
            size_y,
        )?,
        // Front (y = y0, outward normal -Y)
        primitive_plane(
            [x0, y0, z0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            size_x,
            size_z,
        )?,
        // Back (y = y0 + size_y, outward normal +Y)
        primitive_plane(
            [x0, y0 + size_y, z0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            size_z,
            size_x,
        )?,
        // Left (x = x0, outward normal -X)
        primitive_plane(
            [x0, y0, z0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
            size_z,
            size_y,
        )?,
        // Right (x = x0 + size_x, outward normal +X)
        primitive_plane(
            [x0 + size_x, y0, z0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            size_y,
            size_z,
        )?,
    ])
}

/// Construct a 6-face closed NURBS box shell as an ADR-0044 `BrepBodyModel` suitable for
/// `TransientBrepRegistry::create_from_model_definition` (sews into 1 closed shell with 6 faces).
///
/// Example:
/// ```ignore
/// let body = primitive_cube_brep_body([0.0; 3], 4.0, 3.0, 2.0)?;
/// assert_eq!(body.faces.len(), 6);
/// ```ignore
pub fn primitive_cube_brep_body(
    origin: [f64; 3],
    size_x: f64,
    size_y: f64,
    size_z: f64,
) -> Result<BrepBodyModel, PrimarySurfaceError> {
    let patches = primitive_cube(origin, size_x, size_y, size_z)?;
    let faces = patches
        .iter()
        .map(|patch| BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".to_string(),
                bspline: Some(patch.to_bspline_surface_model()),
                ..Default::default()
            },
            ..Default::default()
        })
        .collect();
    Ok(BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel {
                faces: vec![0, 1, 2, 3, 4, 5],
            }],
            wires: Vec::new(),
        }],
    })
}

/// Construct 6 separate bicubic (`degree 3 x 3`, single-span) NURBS surfaces forming a cube of
/// edge length `edge` centred at `center`.
pub fn primitive_cube_bicubic(
    center: [f64; 3],
    edge: f64,
) -> Result<Vec<NurbsSurfacePatch>, PrimarySurfaceError> {
    if !edge.is_finite() || edge <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cube edge ({edge}) must be positive and finite"
        )));
    }
    let half = 0.5 * edge;
    let origin = [center[0] - half, center[1] - half, center[2] - half];
    let bilinear = primitive_cube(origin, edge, edge, edge)?;
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut out = Vec::with_capacity(6);
    for face in bilinear {
        let mut grid = vec![vec![[0.0; 3]; 4]; 4];
        for (i, row) in grid.iter_mut().enumerate() {
            let u = (i as f64) / 3.0;
            for (j, cell) in row.iter_mut().enumerate() {
                let v = (j as f64) / 3.0;
                *cell = face.eval(u, v);
            }
        }
        out.push(NurbsSurfacePatch::new(
            3,
            3,
            knots.clone(),
            knots.clone(),
            grid,
            None,
        )?);
    }
    Ok(out)
}

/// Construct a closed 6-patch bicubic inflated-cube (no-pole) NURBS sphere centred at `center`
/// with `radius > 0`. Every patch has non-degenerate normals everywhere (no singular pole points).
pub fn primitive_sphere_no_pole(
    center: [f64; 3],
    radius: f64,
) -> Result<Vec<NurbsSurfacePatch>, PrimarySurfaceError> {
    if center.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "sphere center must be finite".into(),
        ));
    }
    if !radius.is_finite() || radius <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "sphere radius ({radius}) must be positive and finite"
        )));
    }
    let params = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let mat = collocation_matrix(&params, 5, &knots);

    // 6 cube faces: (normal, u_axis, v_axis) with outward right-handed orientation (u x v = n).
    let faces_basis: [([f64; 3], [f64; 3], [f64; 3]); 6] = [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ];

    let mut patches = Vec::with_capacity(6);
    for (n, u_ax, v_ax) in faces_basis {
        let mut samples = vec![vec![[0.0; 3]; 6]; 6];
        for (i, &u) in params.iter().enumerate() {
            let s = 2.0 * u - 1.0;
            for (j, &v) in params.iter().enumerate() {
                let t = 2.0 * v - 1.0;
                let dir = vec_add(n, vec_add(vec_scale(u_ax, s), vec_scale(v_ax, t)));
                let unit = vec_normalize(dir).unwrap_or(n);
                samples[i][j] = vec_add(center, vec_scale(unit, radius));
            }
        }
        let mut temp = vec![vec![[0.0; 3]; 6]; 6];
        for j in 0..6 {
            let rhs: Vec<[f64; 3]> = (0..6).map(|i| samples[i][j]).collect();
            let solved = solve_linear_system(mat.clone(), rhs)?;
            for i in 0..6 {
                temp[i][j] = solved[i];
            }
        }
        let mut grid = vec![vec![[0.0; 3]; 6]; 6];
        for i in 0..6 {
            grid[i] = solve_linear_system(mat.clone(), temp[i].clone())?;
        }
        patches.push(NurbsSurfacePatch::new(
            5,
            5,
            knots.clone(),
            knots.clone(),
            grid,
            None,
        )?);
    }
    Ok(patches)
}
