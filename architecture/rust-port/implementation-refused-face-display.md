# Display of a body with a refused face

One face that the kernel cannot mesh does not hide its body or its assembly (#4467).

## Method

`mesh_for_display` in `crates/part/src/kernel/prism/mesh/retry.rs` meshes the body as before. Each
face without triangles is then meshed again, alone, with 1/5 and then 1/25
of the chord error. A face that stays refused has an empty list of triangles, and it keeps its name.
If no face has triangles, the result is an error.

Only the named display faces use this method. File export and the geometric decisions refuse an
incomplete mesh, as before.

## Evidence

The tests in `crates/part/src/kernel/prism/mesh/retry_tests.rs` show these results:

- A cylinder has an eccentric hole, and the thinnest wall is 0.3 µm. The kernel refuses the two flat
  faces, and the next attempt gives them triangles.
- A face without a border stays refused. The cylinder in the same body is shown.
- A body without triangles is an error.

## Limits

- A face that stays refused is not visible in the model, in the saved picture of an assembly, and in
  a shaded drawing view. The application does not show a message about it.
- A face that is meshed again has more points on its edges than its neighbors, thus a small gap of
  less than the chord error can be visible, and a section cap can stay open there.
- The kernel can ignore an inner border that it cannot read. The hole then looks filled.
- The cause is in the kernel, and this change does not correct it.
