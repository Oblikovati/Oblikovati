# STEP export after an import

A part or an assembly can be exported as STEP after the import of a STEP file (#4461).

## Method

The kernel keeps one controller for STEP in the process, and the first one stays. The reader records
the plain controller, and the writer with names and colors needs its own one. Thus
`prepare_step_transfer` in `crates/part/src/kernel/kernel_messages.rs` records the controller of the
writer one time, before the first STEP transfer. The reader works with it also.

## Evidence

`crates/workspace/tests/step_export_after_import.rs` imports a file, exports it, and imports the
result. It has its own process, because the controller stays in the process. The fixture
`crates/workspace/tests/fixtures/block.step` is a block of 2 cm from this application.

## Limits

The kernel is possibly the better place for a permanent correction: `STEPCAFControlController`
registers its inner `StepControlController` with the other write actor, and
`XSControlController::record` then finds an entry of the same type and keeps the first one.
