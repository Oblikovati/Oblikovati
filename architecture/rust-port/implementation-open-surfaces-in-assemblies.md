# Open surface bodies in a nested assembly

An assembly that contains an open surface body can go into another assembly (#4462).

## Method

`EvaluatedPart::assembly_body_summaries` gives each body to the assembly. The volume integration
is first, and its result does not change. If it stops and the body is a surface body, the body has
its area and the center of its area, with a volume and an inertia of zero. A sliver face can have
no area, and the center is then the center of its box.

The body stays in the list, because the selection of a component uses its index. The mass of an
assembly does not change: `analysis.massProperties` counts surface bodies only when a shell
thickness is set.

## Evidence

`an_assembly_with_an_open_surface_body_goes_into_another_assembly` in
`crates/workspace/tests/integration/mass_rollup_host.rs` places a block and an open square of
25 cm² in an assembly, and this assembly in another one. It compares the mass, the center, the
number of bodies, the volume, and the area.

## Limits

The area of an open surface body is not kept, thus each evaluation of the assembly integrates it
again.
