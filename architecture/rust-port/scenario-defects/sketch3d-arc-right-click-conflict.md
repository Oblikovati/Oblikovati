# Conflicting right-click observations on spatial arc curve while center is selected

`features/sketch3d/arc/arc.feature` contains two scenarios tagged `@conflicting_observations`
that specify opposite outcomes for the exact same user action (right-clicking a spatial arc
body away from its endpoints while the arc's center marker is selected):

- **Right-click a spatial arc curve while its center is selected** expects the right-click to
  replace selection with the arc curve (blue) and open the curve context menu (`Display Curvature`,
  `Construction`).
- **Right-click a newly created three-point spatial arc while its center is selected** (same file)
  and **Right-click a captured spatial arc body while its center is selected**
  (`arc-selection-fixture.feature`) both expect the center marker to remain the only selected
  object, the arc body to appear in the hover color (green) under the pointer, and the point
  marking menu (`Center Point`, `3D Transform`) to open.

All other spatial arc right-click scenarios in the same feature set (right-clicking the center
while the curve is selected, right-clicking an endpoint while the curve is selected, and
right-clicking the curve while an endpoint is selected) consistently preserve the existing
selection and hover the right-clicked entity. Oblikovati implements this consistent
selection-preserving behavior; the lone conflicting scenario is excluded from native execution
until upstream resolves `@conflicting_observations`. Refs #4207.
