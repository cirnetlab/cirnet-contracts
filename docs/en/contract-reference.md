# Contract reference map

English · [Tiếng Việt](../vi/contract-reference.md)

[Documentation index](index.md)

The [resource manifest](../../contracts/manifest.json) records identities, versions, ownership and visibility. Schema URIs use `https://cirnet.local/`. The offline registry also resolves legacy `https://netcircuit.local/` URIs without fetching schemas over the network.

The [Ecosystem Architecture](https://github.com/cirnetlab/cirnet-rules/blob/master/docs/tai-lieu-kien-tuc-he-thong/cirnetlab-architecture-en.md) assigns shared contract ownership. The [Lab-First Architecture](https://github.com/cirnetlab/cirnet-rules/blob/master/docs/tai-lieu-kien-tuc-he-thong/cirnet-architecture-lab-first-en.md) defines how Lab services use those contracts.

| Owner | Boundary |
| --- | --- |
| Contracts | Canonical CircuitGraph and other schemas, device catalog inputs, Hardware RPC and FPGA logical descriptors, NCAP formats, conformance fixtures, and Rust bindings and generated TypeScript bindings. |
| Remote | Application route registration, behavior and authorization, the OpenAPI export of each API profile, and system release selection. Contracts consumes the reviewed export for SDK generation. |
| Hardware and FPGA | Hardware owns local station behavior and private transport. FPGA owns controller RTL and board evidence. Contracts owns the shared logical shape at those boundaries. |

| Topic | Current boundary and reference |
| --- | --- |
| CircuitGraph | CircuitGraph 1.3 is the canonical exchange. Visual geometry carries no electrical connectivity. See [CircuitGraph](api/circuit-graph.md). |
| Assignment and physical lab | AssignmentDefinitionV3 3.0 references CircuitGraph 1.3. Physical Lab 1.0 has its own version. See [assignment](assignment.md) and [Physical Lab](api/physical-lab.md). |
| Public API and real-time | Remote owns operation registration. The frozen FastAPI handoff preserves the Python API. The native candidate exports its supported operations for its own SDK build. See [release and OpenAPI identities](api/compatibility.md#release-and-openapi-identities). |
| Capture | [NCAP formats](api/ncap.md) describe v1 digital event and v2 sampled formats. Validate layout and limits independently of application version. |
| Editor and memory | See [editor descriptors and properties](../../contracts/design/README.md), [catalog authoring](catalog.md) and [memory images](memory.md). |
| Hardware RPC | [RPC 2.0](hardware-rpc.md) uses `cirnet.hardware.v2`. The published Python profile supports the legacy service name. The native profile uses the canonical service. |
| FPGA envelope | The [control and protocol guide](fpga-protocol.md) describes logical `1.0-scaffold` and conceptual `1.0-reserved`. Physical framing and firmware require hardware evidence. |
| Compatibility | [Frozen anchors](api/compatibility.md) cover supported public wire, schema and NCAP shapes. Add separately versioned contracts for breaking changes. |

CircuitGraph, assignment, Lab, RPC, NCAP and FPGA versions evolve independently from the distribution version. A schema or transport check does not establish electrical safety or physical availability.

## Rust implementation

The `cirnet-contracts-native` crate resolves both schema URI hosts offline from an explicit source root. The 0.3.0-dev.1 build exposes the canonical Hardware RPC descriptor. Its NCAP module returns sampled frame time as an exact decimal numerator and integer denominator. Input strings use Unicode scalar values. [Build, CLI and parity guide](native.md)

## Repository paths

| Path | Responsibility |
| --- | --- |
| `src/` and `build.rs` | Rust contract models, validation, NCAP codecs, generator, CLI and Hardware RPC compilation. `src/python_tests.rs` exposes the test-only PyO3 bridge. |
| [`contracts/`](../../contracts/README.md) | Schema and protocol resources at their registered paths. `circuit/` owns canonical exchange. `design/` owns visual, mounting, geometry and signal schemas. `catalog/mechanics/` owns authored topology and mechanics. |
| [`contracts/catalog/`](../../contracts/catalog/README.md) | Editable device definitions. Rust projects physical part and signal-port catalogs into the runtime paths in `contracts/design-models/`. |
| `contracts/browser/` and [`packages/public-sdk/`](../../packages/public-sdk/README.md) | Checked-in browser projections support local bootstrap and parity. The npm package builds the same consumer layout from a generated projection. `artifacts.json` records historical copies. |
| `packages/format-projection/` | Optional bridge from portable Format Core to canonical exchange. Contracts Core builds and packages independently. |
| `tools/codegen/` and `tools/` | Node emitter and graph checks, native packaging and source identity, and native and SDK verification. `scripts/` keeps the established downstream entrypoints. [Build commands](native.md) |
| [`packages/artifact-paths/`](../../packages/artifact-paths/README.md) | Independently packaged allocator and Python bridge for external outputs. |
| [`tests/fixtures/`](../../tests/fixtures/README.md) and `contracts/fixtures/` | Current conformance inputs and frozen parity oracles. `tests/fixtures/design/` feeds the selected design parity cases into the existing SDK fixture layout. `contracts/design-models/fixtures/` retains the inputs referenced at their existing resource paths. |
| [RPC parity fixture](../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto) | Frozen RPC v2 protobuf used for descriptor parity. The Cargo source archive includes this build input. |
| [Compatibility archive](../history/compatibility/pre-w1-post-w7/README.md) | Historical schema and wire records outside the product packages. |
| [Hardware RPC v1 archive](../history/hardware-rpc-v1/README.md) | Retired protobuf sources preserved outside the product packages. |

The root crate provides Contracts Core. The Format Projection adapter and both
npm packages have their own manifests under `packages/`. Core requires neither
Format Core nor Project Manager.

The [resource alias map](../../tools/resource-aliases.json) lists paths still
used by Interface, Hardware, Embedded Hardware or Remote. Edit the canonical
source and run `node tools/resource-layout.mjs --sync` after changing an
aliased file. The verifier checks byte equality. The Windows bundle projects
the manifest to match its packaged paths. The SDK has its own generated layout
and independent schema and OpenAPI fingerprints.
[Release and OpenAPI identities](api/compatibility.md#release-and-openapi-identities)

## Contract lifecycle

| Contract | Status and use |
| --- | --- |
| CircuitGraph 1.3 | CURRENT for independent exchange |
| CircuitGraph 1.0–1.2 | RETIRED from the native product. See [offline recovery](api/circuit-graph.md#offline-recovery). |
| Hardware RPC 2.0 | CURRENT |
| Hardware RPC v1 | RETIRED, preserved in the history archive |
| Assignment 3.0 | CURRENT for authoring and authorized views. Earlier versions remain in the frozen Foundation revisions. |
| Flexible Mount, Memory Image 1.0 and Physical Lab 1.0 | Independently versioned. See the resource manifest for registered profiles. |

## Relocated implementation

| Previous path | Current source |
| --- | --- |
| `contracts/circuit-schema/` and `contracts/memory/` | `contracts/circuit/` and `contracts/circuit/memory-image.schema.json` |
| `contracts/design-models/` and `device-library/` | `contracts/design/` and `contracts/catalog/` |
| `contracts/physical-lab/`, `contracts/assignment/` and `contracts/public/` | `contracts/lab/` and `contracts/api/` |
| `contracts/hardware/v2/` and FPGA control schema | `contracts/hardware/rpc/v2/` and `contracts/hardware/fpga/` |
| `adapters/format-projection/` and `tools/artifact-paths/` | `packages/format-projection/` and `packages/artifact-paths/` |
| `tools/packaging/` and `tools/verification/` | `tools/` |
| Circuit, capture and historical parity inputs | `tests/fixtures/{circuit,capture,legacy}/` |
