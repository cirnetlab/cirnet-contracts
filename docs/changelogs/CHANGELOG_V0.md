# CIRNET Contracts version 0 changelog

[Changelog index](README.md)

## Unreleased

- Encode typed NCAP1 records incrementally and inspect validated metadata without building event JSON.

- Restore artifact session marker validation and align native package and parity checks with the relocated RPC fixtures.
- Standardize the artifact allocator on the `cirnet_artifact_paths` Python import and `cirnet-artifact-paths` command.
- Consolidate canonical sources and test fixtures. Generate distribution aliases, runtime catalogs and browser projections outside the checkout.

- Keep the editable catalog in one directory, remove unused resource aliases and archive Hardware RPC v1 by protocol version.
- Name historical compatibility records by the baselines they describe and remove the obsolete SDK metadata and verifier environment fallbacks.
- Move the legacy Hardware RPC v2 protobuf to the RPC parity fixtures and archive the dated compatibility records outside the product packages.
- Bind the standard generic resistor to the axial simulation model so powered/DC previews use its authored resistance.
- Add Assignment authoring 3.0 with CircuitGraph 1.3 references. Remove the current CLI and Rust legacy graph migrator. Retain the previous candidate for offline recovery.

- Add explicit component-to-contact and component-to-component physical links to the evolving CircuitGraph 1.3 profile and the Format Core projection adapter.

### Added

- Define the additive Virtual Digital HTTP profile for CircuitGraph 1.3 validation, revisioned circuit documents and experiment creation.

- Define CircuitGraph 1.3 exchange, graph-level validation and generated SDK types.
- Migrate CircuitGraph 1.0–1.2 explicitly and retain precise source data and diagnostics.
- Add optional Format Core projection and a validated schematic import plan.

### Changed

- Pin the projection adapter and Foundation consumer to Format Core
  closure revision `9da9a3f`.
- Organize schemas and the editable catalog by domain while generating compatible resource paths.
- Group the Format adapter, SDK and artifact allocator under packages and simplify tool entrypoints.
- Group circuit, capture and frozen parity fixtures by verification purpose.

- Group CircuitGraph, capture, design validation and generation modules by responsibility.
- Move generator, packaging and verification implementations into their owning tool directories and retain existing consumer entrypoints.
- Centralize fixed-lead and sealed-package parity sources under tests and preserve their SDK fixture paths.
- Standardize English major-version changelog navigation.

### Fixed

- Regenerate the checked-in browser schemas, DTOs, validators and fingerprints for the Virtual Digital profile.

- Align the projection and standalone consumer locks with the published
  Format Core revision that provides checked engineering decoding.
- Require committed consumer locks and complete artifact expectations for
  Foundation activation. Check the projection adapter's declared MSRV and
  retain Hardware RPC descriptor bytes on all qualification platforms.

## v0.3.0-dev.1 — Development

Git tags and GitHub Releases provide no publication date for this development version.

### Added

- Added Windows native packaging and SDK verification with source, crate, descriptor and artifact SHA-256 records.

### Changed

- Migrated the Rust crate, canonical schemas and catalogs, Hardware RPC and NCAP, TypeScript generation and conformance fixtures.
- Replaced the installed wheel dependency with frozen Contracts 0.1.2 outcomes and a normalized Hardware RPC descriptor. Windows CI exercises the same parity cases.
- Updated the contract ownership references to the Ecosystem and CIRNET Lab-First architectures.
- Aligned the active manifest with the native NCAP source and current projection paths. Documented the owners of catalog inputs, generated resources, SDK packaging, developer tools and parity fixtures.

### Fixed

- Fixed Windows CI packaging of the development artifact allocator by passing its directory directly to npm.
- Restored installed legacy wheel parity and the development allocator’s Python bridge regression checks.

**Source**

- [Native implementation baseline](https://github.com/cirnetlab/cirnet-contracts/commit/34b0fbc9a1cc3ecec40c984607450b17d411a317)
