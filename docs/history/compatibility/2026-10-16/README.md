# Compatibility records for 2026-10-16

The folder name records the snapshot date in YYYY-MM-DD format. [Source baseline](baseline.json)
records the pre-W1 source paths, Git provenance and SHA-256 values. [Public wire baseline](public-wire-baseline.json)
records the reviewed post-W7 operation and schema shapes and NCAP layout anchors.
These records document an unpublished baseline. The paths in the JSON files
identify the original sources and are preserved as recorded.

The snapshot's legacy RPC v2 protobuf now lives with the
[RPC parity fixture](../../../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto).
Its SHA-256 remains `d2e0fae4ce917280010a712b5ed1254c9e3043663113a268eb5cde061f3d1175`.
The retired CircuitGraph schema copies can be inspected at the
[historical revision](https://github.com/cirnetlab/cirnet-contracts/tree/b151f9f/contracts/compatibility/2026-10-16).

[Original notes](original-notes.md) preserve the verification instructions from
that period. For current verification commands, see the
[English guide](../../../en/verification.md) or the [Vietnamese guide](../../../vi/verification.md).
