# Unified Foundation Baseline

[Tiếng Việt](../vi/foundation-baseline.md) · [Verification](verification.md)

The [machine-readable selection](../../tests/foundation_consumer/selection.json)
records the source identities and qualification configuration for
`1.0.0-candidate.2`. Format Core is frozen at
`9da9a3fdf37ba757b34146d81cc7c1666ec8bf87`, which contains the schematic fact
reuse verified in Phase 1 Closure. The remaining revision and tree fields
are filled from the approved Manager and Contracts commits containing the
final pins. The workflow requires those identities before source checkout.

## Compatibility matrix

| Domain | State | Selected profile and guarantees |
| --- | --- | --- |
| Native project storage | CURRENT | Format Core 0.2.0 owns the Manifest, Envelope and Package profiles in `spec/core`. The authored `.cirlib`, `.cirsch` and `.cir3d` 1.1 profiles preserve stable scoped IDs, exact revision links and opaque extensions. |
| Historical native data | SUPPORTED | Engineering 1.0, existing native format readers and retained PCB/CAD profiles remain available. Use the selected Format Core schema, migration and codec policies. |
| Rust APIs | CURRENT | Format Core owns storage, limits, validation and recovery. Project Manager owns sessions, bounded contexts, commands and snapshots. The optional adapter depends on portable Format Core and Contracts Core. |
| CircuitGraph 1.3 | CURRENT | Native parse, validation and deterministic write, generated SDK DTO and validator, and explicit migration output. Coordinates are signed 64-bit nanometre decimal strings. Assembly coordinates use finite binary64 millimetres and right-handed XYZW quaternions. |
| CircuitGraph 1.0–1.2 | LEGACY | Existing historical reader, validator and migration profiles retain their frozen schema identities. Exact original bytes and explicit catalog, layout or identity bindings are required where migration cannot infer them. |
| SDK, RPC and wire profiles | SUPPORTED | `@cirnet/contracts` retains its published export surface and validator behavior. Hardware RPC v2, existing OpenAPI profiles and NCAP fixtures retain their schema and compatibility identities. |
| Projection and import | CURRENT | Forward projection records the supplied coherent manifest and streamed-asset digest provenance. The adapter independently checks every buffered native document revision. Reverse projection yields a schematic import plan with explicit bindings, then Project Manager coordinates authoritative Format Core validation. |
| Resource limits | CURRENT | Format Core owns native parse, byte, graph and archive limits. Project Manager applies an additional aggregate context buffer limit. Contracts Core and the adapter apply their existing exchange and projection limits. |

`CURRENT` is the profile selected for new work. `SUPPORTED` is maintained
alongside the current profile. `LEGACY` preserves historical use and documents
migration conditions. `RETIRED` requires a separate lifecycle decision.
This candidate retires no capability.

Native authored data determines electrical connectivity and exact dependency
selection. Reading a project does not resolve dependencies through the network.
Keep original resources for rollback. Retain the manifest, exact resource bytes,
verified package or snapshot, and the corresponding reader and dependency
selection before migrating. Reopen or restore using the matching compatibility
profile, especially when a later format revision requires an explicit migration.
Contract validation establishes document and exchange invariants. Execution
authorization, actual physical topology and electrical safety are separate.

## Dependency selection and baseline maintenance

Repository HEAD tracks independent development. A Git pin selects an
immutable dependency commit, and a lockfile records its reproducible
resolution. The Foundation Baseline records a qualified combination of
source revisions, contracts, dependencies and artifacts. Each repository,
package, schema, protocol, SDK and Foundation keeps its own version.

| Change | Dependency decision |
| --- | --- |
| Documentation, README or changelog | Keep the selected revision. |
| Repository HEAD advances | Keep the selected revision. |
| Internal changes that consumers do not require | Keep the selected revision. |
| Required API or consumer capability | Review and update the affected pin explicitly. |
| Relevant correctness or security fix | Review and update the affected pin explicitly. |
| New Foundation Baseline | Select and qualify immutable revisions deliberately. |

Use full commit pins. The integration workflow compares locked resolution and
source identity with the selection. Reviewed control commits can publish
qualification evidence while the selected source commits stay fixed.

For an upgrade, record its justification, select immutable candidate revisions,
update affected pins and locks, verify compatibility and integration, qualify
artifacts, then activate the baseline. Use the first successful hosted matrix
to review host-specific digests. Record them in the selection and verify them
on a separate run against the same frozen source. Treat environment-dependent
executables and receipts according to their recorded build environment.
Archive each qualified selection, its compatibility matrix and artifact
receipts. Roll back using the previous commits, lockfiles, toolchains and
verified artifacts together with the matching format reader, project data or
snapshot, and migration prerequisites.

## Reproduce qualification

Run **Unified Foundation integration** in Contracts to test the selection on
Windows x64, Linux x64 and macOS. The Linux lane checks each declared MSRV, including the adapter, and
executes the portable Format Core and Project Manager smoke test in Node's WASM
runtime. Format Core's package-only WASM build is compilation coverage.
The Windows lane retains the native bundle and executes the frozen parity gate.
Native bundles outside Windows use the platform CLI, descriptor and Rust crate.
Contracts Core and Format Projection Adapter are qualified as native crates.

The workflow verifies the Git SHA and tree, lockfile bytes, resolved Format Core
source, SDK lockfile and published schema fingerprint inventory. It retains the
selected configuration, resolved Cargo and npm environments, compiler identity,
artifact bytes and SHA-256 inventory. The native Windows receipt independently
verifies the packaged binary, crate and resource bytes. Repeated SDK generation
must produce identical package bytes. A qualified selection requires expected
artifact identities for each platform, including the native distribution, Rust
crate, Hardware RPC descriptor, SDK, exchange graph and applicable WASM module.

Select the approved Manager and Contracts source commits with the frozen
pins. Use the separate Contracts control checkout to record those commits
and their qualification results. Both the selected Contracts source and
control checkout must contain matching committed consumer locks. Hosted
qualification uses the frozen selection. Local verification with the exact
Format Git dependency and pending consumer worktrees is recorded separately.

The standalone consumer example `workloads` measures the small, medium and
large authored fixtures. From its directory run
`cargo run --locked --release --example workloads`. Add `-- --validate` for
full and warm engineering validation and resource-closure timings. Compare
the same example, feature set and compiler across source selections. Use
`-- --serialize` to measure graph validation and raw JSON encoding separately.

A Git commit SHA identifies a revision and history. A Git tree SHA identifies
the Git source tree. A source inventory SHA-256 hashes the stated inventory of
paths and file digests. A content revision SHA-256 hashes exact engineering
bytes. An artifact SHA-256 hashes the generated file bytes. Keep each value
with its verifier, source selection and build configuration.
