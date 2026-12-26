# ADR-0050: One solver positions the components of an assembly

Date: 2026-12-23. Status: Accepted.
Implementation evidence: #4380, #4398.

Boundary: constraints, joints, motion couplings, drive, degrees of freedom, and relationship health of an assembly.
Owner: `oblikovati-assembly`; the numeric method is in `oblikovati-solve`, the exact geometry comes from `oblikovati-part`.

## Context

The first Rust version moved components with a fixed displacement for each axis. It read the text of an entity to
guess a direction, it did not read the picked geometry, and it took the degrees of freedom from a table. Thus a mate
of two faces did not put the faces together, and the health did not agree with the model.

## Decision

1. A relationship is a list of equations between exact primitives (point, line, plane, circle, cylinder, sphere,
   cone). The primitives come from the reference key of a face, an edge, or a vertex, from a work feature, or from an
   origin item. A key that names no geometry is refused by name.
2. One solver (`oblikovati-solve`) solves the equations. The unknowns are the rigid motions of the components that are
   not grounded. Components that have a relationship with each other are one cluster.
3. From the solutions, the result is the one with the smallest motion. A free direction does not drift.
4. The degrees of freedom are the dimension of the null space of the equations at the solution. There is no table.
5. When relationships disagree, the newest one is `inconsistent`. When geometry is missing, the relationship is `sick`.
   The other relationships keep their effect.
6. A joint position, a limit, a lock, and a drive are pins on the same equations. Thus a drive moves all components
   that follow.
7. A drive with collision detection stops at the first position where two bodies have a common volume. The kernel
   measures the volume. A bounding box only rejects a pair, and contact is not a collision.
8. The workspace gives the evaluated components to each assembly request, and it solves the relationships again after a
   component changes. That solution is a derived result and makes no undo step.
9. The saved file has the relationships in the key `assemblyState` of the `model` section.

## Deleted

- The solver for each axis (`assembly_constraint/solver.rs`).
- The conversion of entity labels to directions (`assembly_constraint/entity_ref.rs`).
- The degrees of freedom and the health from tables (`wire_relations_extra.rs`, `wire_relations_health.rs`).

## Alternatives

- **Keep the displacement for each axis, and add cases for picked faces:** rejected. Each new relationship kind needs a
  new case, and two relationships on one component cannot agree.
- **Use the sketch solver:** rejected as the owner of the unknowns. A rigid motion in space is not a point in a plane.
  The two share the numeric core in `oblikovati-solve`.
- **Count the degrees of freedom from a table of relationship kinds:** rejected. Redundant relationships and special
  positions give a wrong number.
- **Test the boxes or the meshes for collision:** rejected. A modelling decision does not read a mesh, and a box makes
  a contact into a collision.

## Interfaces and invariants

- The entry points are `AssemblyDocument::solve_relationships` and the wire methods of `oblikovati-assembly`. The
  workspace gives the evaluated components (`ComponentSnapshotRegistry`); the assembly crate opens no files.
- `GeometrySource` reads all references of one solve. It evaluates the work features of the assembly one time at most.
- A grounded component does not move. A solution that does not satisfy an equation in the tolerance of the solver is a
  health state, not a position.
- The same input gives the same positions: the order of the unknowns and the equations is the order of the document.
- A reference that names no geometry is an error with its text. There is no nearest match.

## Consequences

- A label such as `face:0` is not a reference. A client sends the keys from `model.referenceKeys` or the origin items.
- An angle is in radians and a length is in centimetres, as in the API.
- A direct move of a component in a gear pair does not turn the other gear. The coupling acts on joint positions and
  drives.

## Validation evidence

- Equations, freedom, and contradictions: `crates/assembly/src/positioning/system_tests.rs` and
  `contradiction_tests.rs`.
- The numeric core: `crates/solve/tests/integration`.
- The public contract, with real part geometry, drive, and collision:
  `crates/workspace/tests/integration/assembly_positioning_host.rs`.
- The desktop windows: `crates/head/src/runtime/tests/relationship_window_tests.rs` and
  `relationship_motion_tests.rs`.
- The live scenarios of the assembly area in `crates/bdd` are separate evidence. The backlog receipts tell which of
  them pass.

## Legacy references

- [ADR-0011: assembly positioning solver](https://github.com/Oblikovati/Oblikovati/blob/aa8297d1b0ac33c024f19e54821536d76e8a447a/architecture/decisions/ADR-0011-assembly-positioning-solver.md)
  of the Go application. Retained: one numeric core for sketches and assemblies, and separate residual libraries.
  Changed: the smallest motion selects the solution, and the degrees of freedom come from the null space.
- [ADR-0015](ADR-0015-parameters-and-constraints.md) stays the owner of parameters, units, and the shared numeric core.
  This record owns only the positions of components.
