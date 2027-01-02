# BDD workflow for the Rust port

MCAD-Scenarios is the behavior benchmark. Use the pinned snapshot for runs and
review live source updates in the weekly sync. The Go implementation in
`../Oblikovati` is the architecture and implementation reference. Follow
milestone order, with application and sketch scenarios as acceptance evidence. Do not treat a source
binding, a unit test, or an API-only test as proof of a native UI scenario.

## Restore the pinned source

The source directory is edited without Git. The pinned commit is a local snapshot,
not an upstream revision. Without `OBK_BDD_ROOT`, the native runners and binding
inventory restore and verify a temporary checkout of the pinned bundle. The
checkout is removed when the test thread ends. A gate run requires the pinned
revision, a clean checkout and unchanged content; it rejects diagnostic and
feature or scenario filters. The gate still has its documented accepted sketch
feature list and is not a full sketch-area run.

For a reproducible focused run, restore and verify the checkout explicitly:

```sh
git clone -c core.autocrlf=false --branch snapshot \
  "$PWD/test-utilities/benchmarks/scenario-snapshots/mcad-scenarios-2026-12-27-8197edb.bundle" \
  /absolute/path/to/scenario-checkout
python3 tools/bdd/verify_snapshot.py /absolute/path/to/scenario-checkout
export OBK_BDD_ROOT=/absolute/path/to/scenario-checkout
```

Keep the checkout outside the live source directory. Explicit `OBK_BDD_ROOT`
overrides also support unversioned or dirty diagnostic sources outside the
gate; their identity is reported and they are not pinned acceptance evidence.
Each native run records `source-revision.json`, including the commit and dirty
state before and after the run. A source change during a run invalidates its results. If the source is
not a Git checkout, the report records a null commit and dirty state.

Outline receipts keep one image per example, named from the feature path and the
example's source line. The checker requires and hashes every image; old outline
receipts with a single capture need a new native run. Ordinary receipts keep the
single-capture format. The `--capture` option applies only to ordinary scenarios.

## Discover and triage changes

During the weekly source sync, compare the live directory with the inventory:

```sh
cargo xtask bdd sync /mnt/vininas-projects/MCAD-Scenarios
```

The inventory compares file content hashes, not modification times. It reports
added, changed, and removed files. Scenario counts are declarations, not
executable test counts: an outline can produce multiple cases. The command does
not execute tests and does not claim a pass or failure.

Review every changed file, including edits that keep the same scenario name.
Compare its requirements with the implementation and previous evidence. A
change invalidates all previous results for that file until it is run again.
If a file is renamed, treat the old path as removed and the new path as added.
If a source correction conflicts with observed behavior or other scenarios,
record the conflict in `scenario-defects/` and the relevant issue; do not
silently weaken an assertion.

Each live feature folder has a `BLOCKERS.md` for the scenario author. Record
only issues the author can fix in the scenario source, such as invalid syntax,
contradictory steps, or unclear fixture requirements. Do not include Rust
implementation details or ask the scenario author to fix the Rust port. Track
those gaps in the Rust ledger and GitHub issues. Recheck a reported source
defect before removing it. An empty blocker list does not prove that a feature
passes.

After triage, update the pinned snapshot, source inventory, and reviewed
classifications together. Preserve old receipts as historical evidence when a
source hash changes. The discovery inventory is not evidence that features are
implemented. Check the live source again before committing: it can change while
work is in progress.

A reviewed assignment can use the new source hash while its baseline remains
historical. Set `baseline_source_sha256` to the source that baseline describes;
the baseline-field check treats a mismatch as missing evidence. Keep the old
baseline details and review record for inspection. Update the baseline hash
only after checking the evidence against the current source.

Run `cargo xtask bdd report` after updating the pin. This
regenerates the scenario inventory from the pinned checkout and compares every
field, including inherited capture tags, with the checked-in inventory. A
successful discovery inventory alone does not check those fields. Regenerate
the behavior ledger from the same inputs before committing.

The full gate reports a ledger failure and continues with the independent Cargo
workspace and repository checks. A failed stage still fails the gate.

## Select and implement work

Choose the next ready item in milestone order. Record its scope, problem, and
dependencies in a GitHub issue. Assign each scenario in the classification
file and link the issue. Run `cargo xtask bdd queue`
to see open scenario work grouped by milestone and feature. The queue includes
blocked work, stale evidence, and missing R0 baseline fields; it does not assert
that dependencies are ready. Unclassified scenarios are counted separately.
Use `cargo xtask bdd backlog` for feature-wide totals.
Use the Go source as a design reference and implement through the shared Rust
host operations. Add the appropriate model and host tests, then drive the native
window with mouse and keyboard for UI behavior. Close test windows afterward.

Use these states:

- **Not started**: the requirement is known but not being implemented.
- **In progress**: implementation or focused verification is underway.
- **Blocked**: identify the concrete external dependency or scenario conflict.
- **Verified**: native scenario evidence is recorded for the current inputs.
- **Needs rerun**: source, application code, dependencies, or relevant runtime
  changed after the recorded run.

The source tag `@capture_only` excludes a recorded observation until its
fixture is available. The tag `@capture_host_only` blocks execution until the
named capture host and its installed fixture can be verified; there is no
host-attestation bypass yet. Neither state is a passing scenario. The native
runner reports them as not executed, and the diagnostic report records their
classification.

Do not mark a full feature verified from a subset of its scenarios. Record the
exact filter and cases run. Unbound, skipped, filtered, or unexecuted cases are
not passes. Use full area runs to report area totals; the default sketch gate
only selects its accepted feature list, so it is not a full sketch run.

The receipt capture CLI builds the selected commit from a temporary export with
a new temporary target. It deletes both after the run. This excludes ignored checkout files from the initial build tree and prevents
reuse of previous target artifacts, but it does not bound
compiler settings or external build inputs. Captures remain historical evidence
until issue #3978 is resolved. A full rebuild requires time and disk space.

The CLI copies the registry index into an offline Cargo home. It copies locked
registry archives after checking their SHA-256, and stages Git databases for
locked commits and recursive submodules with Git fsck. Cargo uses fresh source
and checkout directories. The copied index is not authenticated.

The source Cargo config may contain only the current xtask alias and Linux
rpath setting. Other settings are refused until reviewed. All exported Cargo manifests
cannot contain patch or replace tables or paths outside the export. These files
and the lockfile are checked before and after the build. Tools, dependency build scripts, host
files, runtime settings, and changes during the build remain unproven. All locked
registry archives and Git commits, including submodules, must be available in
the local cache. The build needs temporary disk space for these inputs.

Native capture also builds its inventory generator from the selected commit in
a separate temporary offline target. `OBK_SCENARIO_LEDGER_TOOL` does not select
the generator for capture. This adds another build and needs the tool's locked
dependencies in the local cache. The host compiler and caches remain unproven.

## Record test evidence

Each run uses a unique default report directory under
`target/benchmarks/application`. For a known path, give each run its own absolute
`OBK_BDD_REPORTS` directory. An occupied report directory is refused; prior
artifacts are never removed or overwritten by a new run. Use a separate absolute
`CARGO_TARGET_DIR` for each concurrently active worktree. A shared target can
reuse a test binary built from another checkout; discard that run as acceptance
evidence if the binary provenance is uncertain. Keep the target until its runs
finish, then remove task-owned temporary targets when they are no longer needed.
Retain a checked receipt and its artifacts as described in
[behavior receipts](behavior-receipts.md), including:

1. Feature file path and SHA-256 before and after the run. If the hashes differ,
   discard the run as current evidence and rerun against stable source.
2. Rust application commit, relevant uncommitted changes, Martensite dependency,
   operating system, display and renderer setup.
3. Exact command, feature and scenario filters, date, pass/fail/skip counts,
   and the saved Cucumber JSON and JUnit report locations.
4. Remaining gaps, failures, or links to scenario and kernel defect records.

For a focused native run, pass `--area`, `--feature`, and (when needed)
`--scenario` to `cargo xtask bdd run`. The command allocates a guaranteed-fresh
`OBK_BDD_REPORTS` directory under `target/benchmarks/<area>/`, enforces
`--test-threads=1` and `XMODIFIERS=@im=none`, selects the hardware Vulkan GPU
locally (or pinned Lavapipe with `--software-vulkan` or on a private Xvfb), and manages the display
or compositor harness automatically:

```sh
cargo xtask bdd run --area sketch --feature pattern-rectangular
cargo xtask bdd run --area solid-model --feature extrude --scenario "blind"
```

A run prints one line for each scenario at its end: `PASS`, or `FAIL` with the
failed step and its reason. A `TOTAL` line follows for each feature. The same
text is in `summary.txt` in the report directory. Do not write a script that
reads the log.

Use `--jobs` for fast feedback. The command builds one time and starts that
number of processes. Each process has its own Xvfb display, window manager,
accessibility bus, application, profile, and report directory. The processes
take the scenarios from one queue. More than one `--feature` is permitted, and
each one belongs to the `--area` before it:

```sh
cargo xtask bdd run --area sketch --feature fillet --feature trim \
  --area solid-model --feature rib --jobs 4
```

The report directory has the joined reports in the format of a serial run. The
log and the reports of each process are in `jobs/`. The command fails if one
scenario fails, if one process stops, or if a scenario has no result. `--jobs`
needs Linux and the X11 harness; it refuses `--desktop`, `--test`, and the other
compositors. Without `--jobs` and with one feature, the scenarios run one after
the other in one `cargo test`, as in the gate.

Each normal run of a commit without changes stores its results in
`oblikovati-bdd-results` in the common Git directory, by commit and scenario
revision. Thus no worktree repeats a "before" run of another one:

```sh
cargo xtask bdd run --area sketch --feature fillet --baseline HEAD --jobs 8
cargo xtask bdd run --area sketch --feature fillet --compare 7719d60a61
```

`--baseline <commit>` prints the stored summary and runs only the scenarios
without a result. It can run them only for `HEAD` in a tree without changes; for
another commit, or in a changed tree, an absent result is an error. The command
succeeds when each scenario of the baseline has a stored result, also when that
result is a failure.

`--compare <commit>` prints the scenarios with a different result: `NOW PASSES`,
`NOW FAILS`, or `UNSTABLE BEFORE` when the stored runs of that commit do not agree.
It also operates in a changed tree. Use both options together to compare two
commits without a new run.

A run does not store its results when the tree has changes or a new commit
arrives during the run. `--diagnostic`, `--test`, `--desktop`, `--compositor`,
`--root`, `OBK_BDD_ROOT`, `OBK_BDD_BIN`, and `OBK_BDD_DESKTOP_BINARY` also
prevent it. A scenario without a result, because its job stopped, stays absent.
A failure from a computer with too much work stays in the store: run the
scenario again without `--baseline` to add a second result.

All worktrees share one limit for the scenarios that run at the same time. The
limit is half of the processor threads; `OBK_BDD_SLOTS` changes it for one
command. Each scenario of `bdd run` waits for a free slot in
`oblikovati-bdd-slots` in the common Git directory. The slot is a file lock,
thus the system releases it when the process ends. The gate and `--test` do not
use slots.

The command builds the application before the time limit of the first test
starts. Set `OBK_BDD_BIN` to use an application that you built.

To run one live test, give its name (or the start of its name) to `--test`. A
name without a match is an error:

```sh
cargo xtask bdd run --test live_native_click
cargo xtask bdd run --test live_native_click --compositor wayland-weston
```

Live tests use a private X11 display, and Lavapipe draws on it, because Xvfb has
no DRI3 for a hardware driver. A direct `cargo test` or `nextest` run on the
desktop of the user is refused: its clicks can go to other applications. Add
`--desktop` to give the desktop to the test (it sets
`OBK_BDD_USE_DESKTOP=1`). The display must have a window manager.

Use `cargo xtask bdd steps` to find undefined or ambiguous steps without
opening a window. It prints each unbound and each ambiguous step, and it writes
`step-bindings.json` to a fresh report folder:

```sh
cargo xtask bdd steps --area sketch --feature pattern-rectangular
cargo xtask bdd steps --area application
```

## Where to write a step

| Crate | Contents |
| --- | --- |
| `crates/bdd-<area>` | The steps of one area: `application`, `assembly`, `drawing`, `part`, `sketch`, `sketch3d`, `surface` |
| `crates/bdd-core` | The driver of the application, and the checks and actions that more than one area uses |
| `crates/bdd` | The runner: it links all areas and has the test programs |

An area must not depend on another area; `archguard` refuses it. When a second
area needs a function of an area, move the function to the same module path in
`crates/bdd-core`. A changed step then compiles only its own crate and the test
program, but a change in `bdd-core` compiles all areas: keep it small.

A new area needs its crate, a line in `tools/build/src/bdd_crates.rs` and in
`archguard/rules.rs`, a link in `crates/bdd/src/lib.rs`, and its name in
`KACHE_INCREMENTAL_CRATES` in `.cargo/config.toml`.

## Find steps without a binding

The test `each_pinned_step_has_one_binding` in `crates/bdd` fails for a pinned
step without a binding or with two. The list
`crates/bdd/tests/pinned_step_bindings/known-missing.txt` has the steps that had
no binding when the test was made. When you bind a step, remove its line and
decrease `MAX_KNOWN_MISSING`; never add a line.

A successful diagnostic only confirms that it wrote a valid report.
Use the native benchmark to verify behavior.

For live foreground desktop and MCPBridge screenshot verification, launch the
application through `cargo xtask app` (pass `--headless-display` to force
managed Xvfb+Openbox and `--mcp-bridge` to allocate and print `OBK_MCP_ADDR`):

```sh
cargo xtask app --mcp-bridge --open path/to/part.opd
cargo xtask app --headless-display --mcp-bridge
```

On Linux, use the `--compositor` flag on `cargo xtask bdd run` to manage
private X11/Xvfb, Wayland Weston, Wayland Labwc (+Waybar), or AT-SPI desktop
sessions with automatic child-process cleanup:

```sh
cargo xtask bdd run --area application --feature main-window-frame --compositor atspi
cargo xtask bdd run --area application --feature main-window-frame --compositor wayland-weston --scenario "Maximize"
cargo xtask bdd run --area application --feature main-window-frame --compositor wayland-labwc --taskbar --scenario "Minimize and return from the taskbar"
```

The AT-SPI harness starts Xvfb, Openbox, tint2, and AT-SPI (install those tools
and Python GI bindings first) and checks screen bounds on X11 or
window-relative bounds on Wayland.

For nested Weston runs (`--compositor wayland-weston`), the harness starts a
private Weston compositor with `--debug` inside Xvfb, thus XTest input goes
through Weston to the application and `ydotool` is not necessary. It sets
`OBK_BDD_WESTON_DEBUG` and `OBK_BDD_WESTON_NESTED_X11=1`, and tears down all
processes on exit or signal. For perimeter-resize cursor tests, run
`python3 tools/bdd/compositor/cursor_theme.py "$XCURSOR_PATH"`
and set `XCURSOR_THEME=oblikovati-frame`. Stock Weston 13 ignores xdg-toplevel
minimum size during desktop-shell resize; apply the
[private Weston 13 test patch](receipts/2026-11-26-wayland-minimum-frame-4063/weston-13-min-size.patch)
before building Weston for the overshoot scenario (while
`native_close_at_minimum_size_exits_with_a_clean_part` runs on stock Weston).

For nested Labwc runs (`--compositor wayland-labwc`), the harness binds Alt+F4
to Close and adds Waybar when `--taskbar` is passed (install Waybar with its
`wlr/taskbar` module or set `WAYBAR_BIN`).

The Linux docking-system restart scenario also starts the desktop executable
twice. Build `oblikovati` from the same source as the test, and set
`OBK_BDD_DESKTOP_BINARY` to its absolute path. Run with an X11 window manager,
a 1440 × 900 display, XTest, and ImageMagick `import` and `compare`. The
scenario writes the before and after images and saved layout to the report.
It uses an isolated settings directory and closes both application processes.

The report directory is local output, not durable evidence. Preserve its
required artifacts in the repository and link them from the receipt. If reports
are lost, the run remains historical context, not current acceptance evidence.
Do not sum reports from different revisions, changed scenario files, or
overlapping filters as a current total.

## Check the capture pipeline

Use the real native capture check to exercise report reservation, the capture
CLI, receipt publication, and receipt validation together. Select a new output
directory under `architecture/rust-port/receipts` and run on a configured
display. For example, on Linux with Lavapipe:

```sh
cargo xtask bdd capture \
  --scenario-id scenario:233169e6ac19c7ddb757045b4193b135178c2e3e5089bebbc1fc574f8784e861 \
  --output architecture/rust-port/receipts/UNIQUE_RUN \
  --renderer 'Vulkan Hardware GPU under Xvfb'
```

The check restores a temporary pinned checkout, runs the native scenario,
publishes the receipt, and validates it again. Review the capture before
marking the scenario verified. The optional `--scenario-id` selects another
reviewed declaration.

## Diagnose a feature

Pass `--diagnostic` on `cargo xtask bdd run` to write `gap-report.json`.
The runner uses the native window and continues after a failed or unbound step.
It marks subsequent step results as tainted because the earlier failure may have
changed the world. The report includes the exact feature text and is discarded
if that source changes during the run. Ambiguous bindings and window setup
failures have their own classifications. A fixture tag alone does not establish
that a fixture is missing; investigate fixture failures before classifying them.

Diagnostic results are for sizing work. Run `cargo xtask bdd run` without
`--diagnostic` to collect acceptance evidence.

Use `--area <advanced-surfacing|application|assembly|drawing|sketch|sketch3d|solid-model>`
with optional `--feature` to select the target benchmark area.

## Inventory scenario declarations

After restoring and verifying the pinned checkout, generate the source inventory:

```sh
cargo xtask scenario-ledger "$OBK_BDD_ROOT" \
  e76cb749ed43c73a91c24854057da7c890041f51 > /absolute/path/to/source-inventory.json
```

The command requires a clean checkout at the requested commit and reads its
features twice. IDs use the feature path and scenario name; a rename creates a
new ID and requires review. Each outline counts once as a declaration, not as
its expanded executable cases. Invalid Gherkin files retain provisional
scenario declarations marked blocked with their parser error. The checked-in
`behavior-source-inventory.json` is a source inventory: its null milestone,
owner, and receipt fields do not establish implementation or acceptance.
Do not overwrite future behavior classifications with this raw inventory.

## Scenarios without a check

A step that calls `expect::not_implemented` fails always, because nobody wrote
its check. `cargo xtask bdd report` shows these gaps for each area in
`missing_checks` (#4405). To count them for one checkout, use:

```sh
cargo xtask scenario-checks "$OBK_BDD_ROOT"
```

`scenarios_without_a_check` counts the declarations with one such `Then` step or
more. These scenarios cannot pass. `then_bindings_without_a_check` counts the
step functions that need a check. Two areas can use the same binding.

## Feature-by-feature run inventory

Work on one feature until all its scenarios pass. Before implementation and
verification, read its `.feature` file and its available `FUNCTIONAL.md`,
`VISUAL.md`, `FIXTURES.md`, `BLOCKERS.md`, and reference images. Check fixture
and visual assumptions against those files. Record the hashes of supporting
files used for the run; a changed supporting file requires review as well.
To inspect the live source and its recorded full-feature runs, use:

```sh
cargo xtask bdd progress /mnt/vininas-projects/MCAD-Scenarios
cargo xtask bdd progress
```

The report includes the current SHA-256 of each `.feature` file, its scenario
declaration count, and the number of scenarios passed in the recorded run. A
feature is `green` only when the source hash matches, the report hash matches,
every scenario and its source steps are present, and every step and cleanup
hook passed. A source change becomes `source_changed`; a change to a recorded
supporting file becomes `support_changed`. A removed feature is listed separately. A `blocker` on a hash-matched result reports the feature as
`blocked`. Matching scenario passes still count unless the record lists them
as unproven. For outlines, the inventory
checks every example against a parsed scenario snapshot when its feature hash
matches. A run may provide a separate parsed inventory and its SHA-256 in
`scenario_inventory` and `scenario_inventory_sha256`; generate it with the
standard `cargo xtask scenario-ledger` from a clean snapshot of the source.
For a local unversioned source, `cargo xtask scenario-local-ledger "$OBK_BDD_ROOT"`
generates a double-read snapshot labeled `unversioned`. It supports the feature
progress inventory but does not establish strict verified acceptance.
Changed outlines without a matching parsed inventory need further review.
Ordinary scenarios with backgrounds, rules, tables, or docstrings require a
parsed inventory with `arguments_recorded` set and the native runner's
`scenario-arguments.json`. Record the latter as `scenario_arguments` and its
SHA-256 as `scenario_arguments_sha256`. The runner captures parsed arguments
before each scenario and binds the capture to the Cucumber report hash. The
inventory compares every argument and background
against the source snapshot, then checks results and cleanup. Old reports and
source snapshots without argument evidence remain uncounted. Outline arguments
retain their separate, stricter review rule.

After running a whole feature, retain its Cucumber report and other artifacts
under `receipts/`, then add the source hash, report path and hash, tested commit,
command, and environment to `feature-run-results.json`. To retain runs for
several versions of one feature, put the records in that feature's
`by_source_sha256` object and use each feature hash as its key. The report
selects the record that matches the source it reads. Check the feature hash
before and after the run. A green entry means that the complete recorded run
passed at the listed application commit; it does not prove later application
commits. It is distinct from the stricter verified acceptance ledger and its
build-provenance requirements.
