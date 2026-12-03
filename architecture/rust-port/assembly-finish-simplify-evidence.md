# Assembly Finish and Simplify evidence

Issue #3963 is implemented and verified on `rust-work`.

## Closed scenario specification

`MCAD-Scenarios/features/assembly/assembly-document-loading/BLOCKERS.md` closed
the former specification blockers for Assembly `Finish` and `Simplify`:

- On the `Assemble` ribbon, `Finish` lives under `Appearance` and `Simplify`
  lives under `Simplification`.
- In Express Mode, `Load Full` is enabled while `Finish` and `Simplify` are
  visible and disabled.
- After `Load Full`, `Load Full` disappears and both `Finish` and `Simplify`
  become visible and enabled without being invoked.
- On an unsaved assembly, `Finish` opens its Properties panel (Cancel closes
  without changing the assembly) and `Simplify` shows a save-required notice
  (OK returns to the assembly without opening Save As).
- On a saved assembly, `Simplify` opens its configuration panel; accepting
  default `New Part File` settings opens a new active Part document with the
  simplified solid bodies and a source-assembly reference while keeping the
  original assembly tab open, and `Ctrl+S` writes it to the configured output
  path without opening Save As.

## Implementation and verification

- Ribbon gating and `assembly/assembly-document-loading` live bindings landed
  in `6117bda9f` (`c86616e93`): `RibbonPanel::AssembleAppearance` (`Finish`),
  `RibbonPanel::AssembleSimplification` (`Simplify`), `GuiFinishAction::Open`
  and `GuiSimplifyAction::Open` disabled while `state.active_express()` is true
  and enabled after `Load Full`.
- Assembly `Simplify` panel, presets, envelope/filter controls, and `New Part
  File` output workflow landed in `7ede4f9ec` (`efdb33b5e`).
- Native Xvfb/X11 verification on `feat/3963-assembly-ribbon-finish-simplify`:
  - `assembly/assembly-document-loading`: 2/2 scenarios, 30/30 steps passed.
  - `assembly/assembly-finish`: 2/2 scenarios, 26/26 steps passed.
  - `assembly/assembly-simplify`: 17/17 scenarios, 278/278 steps passed.
  - `application/document-saving` (`Save a generated part at its assigned
    output location`): 1/1 scenario, 12/12 steps passed.
  - `x11_opens_express_assembly_and_loads_full_geometry`: passed, asserting
    `Finish` and `Simplify` disabled in Express Mode and enabled (uninvoked)
    after native X11 `Load Full`.
