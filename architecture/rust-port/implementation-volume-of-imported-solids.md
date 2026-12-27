# Volume of an imported solid with an opening

`measured_volume` in `crates/part/src/kernel/checked_shape.rs` measures the volume, the center,
and the inertia of a shape for the queries, the checks, and the features (#4459).

## Method

1. The direct analytic integration of the kernel measures the shape. Its result does not change.
2. The direct integration can stop with an error, for example on a face whose cut goes around an
   opening. After each error, the adaptive integration (`volume_properties_eps`) measures the
   shape.
3. The adaptive result is used only if each face gets to the relative error `ANALYTIC_VOLUME_EPS`.
   If not, the error of the direct integration stays.

The error of the adaptive integration is for the volume of each face. It is not a limit for the
error of the full body, the center, or the inertia.

## Evidence

The tests are in `crates/part/src/kernel/checked_shape_tests.rs`. The fixture
`crates/part/tests/fixtures/wall_with_a_round_hole.step` is a wall between two cylinders (radii 30
mm and 35 mm, height 30 mm, cut at x = 20 mm) with a round hole (radius 8 mm) along X. It was made
for this test with build123d (Open CASCADE), because a shape from the kernel of the application
does not stop the integration. It has no data of a product or a person, and it has the license of
this repository.

| Value | Numerical integral | Largest permitted relative difference |
| --- | --- | --- |
| Volume | 7834.454272 mm³ | 0.000001 |
| Center on X | 27.780755 mm | 0.000001 |
| Inertia X, Y, Z | 2844057.379, 764539.793, 2313792.512 mm⁵ | 0.000001 |

The integral uses Gauss-Legendre points in cylindrical coordinates and does not use the kernel.

## Limits

The kernel is possibly the better place for a permanent correction. The area integral is a
different function and does not change.
