# Colors of the parts in an assembly

The assembly view draws each component with the appearances of its part (#4454). The code is in
`crates/workspace/src/component_colors.rs`.

## Rules

- An appearance of the active design view has priority. Without it, the appearance of the face has
  priority, then the body, then the part.
- All copies of one part use one tessellation. Each copy has its own triangles in the assembly,
  because its place is different.
- A component without an appearance keeps the default color.

## Evidence

The integration tests in `crates/workspace/tests/integration/component_colors.rs` read the display
data of an assembly. They cover a part, a body, a face, a component in a subassembly, and the
design view. The tests do not compare rendered pixels.

## Limits

- An appearance that a subassembly gives to its own component is not visible in the parent.
- An Express view is one saved picture with one color.
- The WebAssembly host does not read the colors of the meshes.
