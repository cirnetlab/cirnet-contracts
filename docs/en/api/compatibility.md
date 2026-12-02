# Supported compatibility anchors

English · [Tiếng Việt](../../vi/api/compatibility.md)

[Documentation index](../index.md)

## Release and OpenAPI identities

System 0.1.4 selected the published 0.1.2 wheel and SDK in the original repository generation. This repository produces the Rust crate and SDK at 0.3.0-dev.1. Remote records candidate source, filename, size and SHA-256 for each selected artifact.

| Field or domain | Meaning |
| --- | --- |
| `openapi: 3.1.0` | Specification used to read the handoff. |
| Frozen `info.version: 0.1.2` | Version of the FastAPI handoff document. Its SHA-256 is `dc39c874386eba2b58f8b5c631cbee0d63ded86cf287aea63f54e4a237ff8f08`. |
| Native `info.version: 0.2.4` | Version of the document exported by the Remote 0.2.4 candidate, derived from the frozen handoff. This export has its own digest and supported operations. |
| `/api/v2` and `operationId` | The path selects a wire variant. The case-sensitive ID identifies an operation and its generated binding. |
| DTOs, schemas and wire formats | CircuitGraph, assignment, RPC 2.0, NCAP and the FPGA envelope have independent versions. |

The two OpenAPI version fields follow separate definitions in the [OpenAPI 3.1.0 specification](https://spec.openapis.org/oas/v3.1.0.html#info-object). Remote owns the exported operations. Preserve the frozen bytes and fingerprint, including metadata. Verify the candidate SDK against the exact native export, and record both the raw export SHA-256 and packed SDK SHA-256. The generated OpenAPI fingerprint describes the normalized projection. A candidate SDK generated from the frozen FastAPI handoff has a different compatibility scope.

Use [SemVer](https://semver.org/) for the crate and npm SDK. During 0.x, each supported profile keeps its published operation IDs and declared compatibility until an explicit retirement decision. Classify a changed binding or operation ID as a source change, a changed route, DTO, MIME or protocol as a wire change, and changed authorization, errors or effects as a behavior change. Record the requirement or decision, affected producers and consumers, migration, exact artifact identities and the tests that establish the supported scope. An operation suffix such as `V2` carries no package-version requirement.

During migration, clients use the selected profile's operation binding. An unknown result of a write calls for explicit reconciliation through the documented read operation before any intentional resubmission.

## Virtual Digital API candidate

The additive Virtual Digital profile declares six `/api/v3` operations for CircuitGraph 1.3 validation, circuit records and experiment creation. Its document DTOs identify profile `3.0`. Experiment creation selects an owner-scoped Remote document and its immutable revision. Native projection provenance travels in the graph. Run, Stop, results, capture transport and Hardware RPC use their existing contracts.

The profile extends the handoff beside Foundation `1.0.0-candidate.2`. Select its verified OpenAPI fragment with a compatible Remote build and generate the SDK from that server's exact export. [Profile schemas](../../../contracts/api/virtual-digital.schema.json) · [OpenAPI fragment](../../../contracts/api/virtual-digital.openapi.json)

The generated browser projection includes the profile's DTOs and validators. Operation bindings for `/api/v3` come from the compatible Remote export. Regenerate the projection and its fingerprints in the external artifact session after a schema or manifest change. [SDK verification](../native.md#generate-and-verify-the-sdk)

## Verification and historical records

The Rust generator checks operation ID uniqueness across direct HTTP operations in the handoff before selecting SDK routes. It recognizes operation DTOs through `x-cirnet-contract` and rejects unsupported operation-bearing shapes such as webhooks, callbacks and referenced path items. Run the current SDK, NCAP and RPC checks from the [verification guide](../verification.md).

The [Pre-W1 and post-W7 archive](../../history/compatibility/pre-w1-post-w7/README.md) preserves the unpublished pre-W1 source and post-W7 public wire snapshots as repository history. The [RPC parity fixture](../../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto) retains the frozen protobuf bytes for descriptor comparison. The native runtime bundle ships the canonical RPC contract.

## Name migration

Current schema hosts and the RPC v2 package use canonical CIRNET names. The native package exposes the canonical descriptor, and the offline registry resolves the supported schema URI aliases. The original spelling comparison and the health service aliases are recorded in the [archived notes](../../history/compatibility/pre-w1-post-w7/original-notes.md).

The frozen handoff compares `cirnet_session` and `X-CIRNET-CSRF` as exact aliases for `netcircuit_session` and `X-CSRF-Token`. It records credential types, locations and requirements along with both capture media types. The Python profile exercised dual cookie, header and capture Accept behavior. The native candidate uses the canonical credentials and capture MIME. [Capture transport by profile](ncap.md#http-transport-by-profile)

CircuitGraph 1.3 is the current graph exchange profile. The [CircuitGraph recovery guide](circuit-graph.md#offline-recovery) points to the retained candidate for 1.0–1.2.
