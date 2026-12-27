# Work features and options in a saved part

Each feature that a part can have goes to a file and comes back from it (#4458).

## File format

`serde_yaml_ng` refuses an enum variant with data immediately in a variant of another enum. A
field that has such a value uses `serde_yaml_ng::with::singleton_map`:

- A variant with data is a mapping with one key, for example `Feature: 3`.
- A variant without data is one word, for example `Origin`. This is the same text as before, thus
  the files that could be saved before still open.

A work axis has two fields, `kind` and `value`. The mapping with one key does not work for it,
because two of its kinds have named fields with an enum. In JSON, such a field then has a YAML tag
as text, and the JSON cannot be read.

The version numbers do not change, because no file could have the new form. An application from
before this change refuses a file with it.

A chamfer that keeps `automatic_edge_chain` now has recipe version 2, as with its other options.
The option is on by default, thus most new chamfers have version 2 and use its evaluation. The
geometry is the same, but the key of the body can be different after a derived feature. An older
file does not contain the lost value, and opens with the option off, as before.

## Evidence

The tests in `crates/part/tests/vertical_slice_completeness/saved_kinds.rs` save and open a part
with each feature kind, and compare the definitions. Other tests cover the five work axes from
geometry, a point on a point, a coil about a work axis, and a sketch on a work point. The work
axes also go to JSON and back. One test keeps the text that older files have for a point on the
center point. `a_file_keeps_a_work_axis_from_two_planes` in
`crates/workspace/tests/integration/assembly_work_planes_4428.rs` does the same for an assembly.

## Limits

The extent of Extend Surface to a plane, the direction axis of a freeform thicken, and the
projection of an origin axis have the same correction. No command of the application makes them
now, thus they have no test.
