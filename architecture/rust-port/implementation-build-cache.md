# Rust compiler cache

Issue #3804 adds [Kache](https://github.com/kunobi-ninja/kache) 2.0.0 to local
Make builds and the shared CI setup. Both the client and engine are pinned.
The installer checks the release archive SHA-256 before extraction. It installs
only those two binaries in `.tools`; it does not change global Cargo settings.

## Local commands

Run `make cache-tools` once, then use `make build`, `make test`, or `make gate`.
`make tools` also installs the cache tools. Run `make cache-stats` to read JSON
statistics. Use `make BUILD_CACHE=off build` to build without a compiler wrapper.
The full gate still requires the pinned Kache version in the tool inventory.

Each worktree keeps its own Cargo target directory. The cache store defaults to
`oblikovati-kache` under the absolute Git common directory. This permits reuse
between worktrees without shared Cargo target locks. A source archive without
Git uses `.cache/kache`. Set `KACHE_CACHE_DIR` to select another store.
`KACHE_CONFIG` selects the project configuration explicitly, including compiler
calls that run from dependency source directories. Direct local Cargo commands
do not enable the wrapper automatically.

A retained-output probe initially reported 21,570,287,803 registered bytes under
a 4 GiB budget. Enabling shared-entry eviction reduced it to 3,853,004,009 bytes.
The target file set and native executable SHA-256 stayed unchanged. This checks
cache eviction separately from target removal.

The local store has a 100 GiB entry budget. With 32 GiB, five parallel worktrees
filled it in less than one day, and 587 results were compiled again in 24 hours
after their eviction. Shared entries may be evicted from
the cache while Cargo retains its own output links. This prevents retained
targets from exempting entries from the configured budget. Automatic target deletion and target sharing
are disabled. Worktree and target cleanup remain the caller's responsibility.
No remote cache credentials or global cache configuration are installed.
These settings follow the upstream
[configuration](https://ninja.kunobi.com/docs/kache/getting-started/configuration)
and [worktree guidance](https://ninja.kunobi.com/docs/kache/getting-started/worktrees).

## CI

The shared setup uses the official Kache action at commit
`ad7317540dcdd71c904f7a60a87b620a0c0e67ed`, with Kache v2.0.0 and a 4 GiB cache.
The action supplies the wrapper and GitHub cache storage for direct Cargo calls.
PR comments are disabled. Make preserves the action's cache environment.
C and C++ compiler wrapping is not enabled by this change.

The Make fixture selects its named fake through the explicit `CARGO` executable
input, including paths with spaces. It does not depend on inherited executable
lookup. The original fixture reached the real Cargo in both macOS native jobs.

The full hosted gate at `8b463c90` exhausted its runner disk. Its check annotation
reports `System.IO.IOException: No space left on device`; the runner could not
publish a complete job log. CI now disables incremental compilation and selects
`line-tables-only` debug information for the dev and test profiles. This retains
filename/line backtraces while removing type and variable debug information, as
specified in the [Cargo profile reference](https://doc.rust-lang.org/cargo/reference/profiles.html#debug).
Assertions, overflow checks, optimization levels, coverage instrumentation, the
workspace inventory, and release profiles are unchanged. The full gate still
builds and tests every target. Hosted qualification remains required.

## Measured application build

On Linux x86-64, build source `e41f0af7348beb5a4a1cc829ddbde0f794a411f4`
with `cargo build --locked -p oblikovati-head --all-features` and four build jobs.
Use two separate worktrees, empty private Cargo targets, and one scoped store.

| Run | Seconds | Local hits | Misses |
| --- | ---: | ---: | ---: |
| Cold cache | 154.324 | 0 | 190 |
| Second worktree | 27.710 | 149 | 1 |

The second build took 82% less time, or about 5.6 times less time. This compares
cold and warm Kache builds; it is not a cache-disabled baseline. Both executable
SHA-256 values were
`3293a1dfdb3dc16fb01aaf2d1696fc02f837cd53aa0a12a9e62e0613d131d140`.
Both executables passed a two-frame native window smoke test under Xvfb.
The reported hits are actual compiler cache hits, not Cargo `Fresh` results.
These results establish local cross-worktree reuse, not hosted CI speed.

Tests cover six desktop archive pins, limited extraction, bad checksum refusal,
download cleanup, Make paths with spaces, and the cache-disabled build path.

## One crate for each area of the live scenarios

Before 2026-12-30, `crates/bdd` had all step bindings, and it used 53% of the
compile time of one day. The steps of each area now have their own crate
(`crates/bdd-<area>`). Measured on the same computer with a load of 4 to 6, after
a change of one step of the sketch area (#4429):

| Command | One crate | One crate for each area |
| --- | ---: | ---: |
| `test --test pinned_step_bindings` | 63 s | 22 s |
| `check`, second run | 28 s | 8 s |
| `check`, first run | 71 s | 23 s |

A change in `crates/bdd-core` compiles all areas, but in parallel: 23 s.

## Native display lifetime

The CI display uses Xvfb `-noreset`. A reset-enabled server discards its state
when the last client closes. The native suite opens and closes independent
clients, so it needs the same persistent server lifetime as a real desktop.
A separate integration test creates an atom, closes its connection, reconnects,
and verifies that the atom remains. It fails with default Xvfb and passes with
`-noreset`. This changes the display fixture; application assertions and capture
deadlines are unchanged.
