# Rolled edges: Fillet Flange, Tube Flange, Panel Gap

Issue: #4405. Decision: [ADR-0051](../decisions/ADR-0051-rolled-edges-in-the-blend-engine.md).

## Parts

| Part | Place |
| --- | --- |
| Engine: curve, wall, ball, section, surfaces, trim, ranges | `crates/part/src/surfacing/fillets_blends/edge_roll/` |
| Slices: arguments, panel, stations, refusals | `crates/part/src/features/surfacing_slices/rolled_edge/` |
| Ribbon | `crates/gui/src/ribbon_advanced_surfacing_entries.rs` |
| Command words `FFL`, `TFL`, `PGAP` | `crates/command-core/src/cmdline/vocab_surfacing.rs` |
| Direction of the view | `crates/head/src/runtime/view_projection.rs` |
| Live steps | `crates/bdd-surface/src/steps/advanced_surfacing/surfaces_ext/` |

The wire kinds are `filletFlange`, `tubeFlange`, and `panelGap`. The arguments are the types of the contract 0.174.0.

## Tests against analytic values

- On a flat plate, the tests compare the contact, the end of the roll, the end of the flange, the radius, and the
  tangent at the contact with the values of a circle.
- A tube on the end of a cylinder is compared with a torus.
- The area of a trimmed plate is compared with the plate without its strip, also for a plate with an oblique side.

## Refused by name

- A sharp corner between two selected curves.
- An edge between two faces.
- The automatic trim with a range that is not 0 to 1, for a curve inside the panel.
- The shift method `filletOnly`, a tangent end for a tube, the structure options other than their defaults, and the
  gap check.
- A wall that is less than 1 degree from the panel, and a ball that does not touch the panel.

## Scenarios

`cargo xtask bdd run --area advanced-surfacing --feature <name>` on 2027-01-02:

| Feature | Passed | Remaining |
| --- | --- | --- |
| `fillet-flange` | 10 of 10 | |
| `panel-gap` | 7 of 7 | |
| `tube-flange` | 7 of 8 | `tube-flange-02`: the panel does not have the captured options Explicit Control, Auto Update, Continuity Check, and Create Metadata |
