# Unified Foundation Baseline

[Tiếng Việt](../vi/foundation-baseline.md) · [Verification](verification.md)

The [machine-readable selection](../../tests/foundation_consumer/selection.json)
identifies repository versions, toolchains, lockfile digests and the exact Git
identities required for qualification. `1.0.0-candidate.2` is pending approval
of the closure source commits. Empty revision and tree fields block the
workflow before source checkout. The published hardening API at `ac2281a`
provides a coherent dependency selection for local testing. The final
selection will use the approved Format Core commit containing the closure
changes. The Foundation version remains independent of package and schema versions.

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

Use a reviewed selection update when approved commits are available. Update Format
Core pins and lockfiles to the approved Format commit, then select the immutable
Manager and Contracts commits that use those pins. The workflow control checkout
can select an earlier Contracts commit, avoiding a self-referential commit field.
The selected Contracts commit must contain the consumer lock. The control
checkout must contain the same lock. Record local path-overlay verification
separately from exact-revision qualification.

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
