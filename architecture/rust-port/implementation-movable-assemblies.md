# Assemblies in a folder that moves

An assembly opens with its components after its folder moves (#4455). The code is in
`crates/workspace/src/component_paths.rs`.

## File format

The model keeps the full path of each component. The section `references` has one row for each
component file, in the layout of the Go application:

- `fullFileName` is the path in the model.
- `relativeFileName` is the path from the folder of the assembly, with `/` on all systems. A
  component outside that folder does not have it.
- `locationType` is `ownerDirectory` for a row with a relative path.

Other fields that the Go application wrote in the row of a component stay. The section is not a part
of the recipe digest, because the place of a file is no change of the model.

## Rules for a different folder

- When the old file is gone, the assembly uses the file beside it.
- When the old file is still there, the assembly uses the file beside it only if the two have the
  same content or the same `internalName`. Thus a copied folder uses its own components, and a
  different part with the same name does not replace a component.
- In all other conditions, the component keeps its full path. A missing component stays missing and
  keeps its relative path for a later open.
- The item numbers of the bill of materials get the new paths, because the paths are their keys.

The Go application tries the full path first. For a copied folder, it uses the source components.

## Evidence

The tests are in `crates/workspace/src/component_paths_tests.rs` and
`crates/workspace/tests/integration/component_paths.rs`. They cover moved and copied folders, a file
alone in `OldVersions`, templates, missing components, item numbers, and paths from Windows on a
different system.

## Limits

- Drawings and derived parts do not follow a move.
- An old subassembly gets its relative paths at its next save.
- A row for a file that is not a component does not stay after a save. The Go application writes such
  rows for the sources of derived tables.
- When the old file is gone, the assembly does not compare the identity of the new file.
