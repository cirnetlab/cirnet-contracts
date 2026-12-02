# Hardware RPC resource identities

[The canonical lifecycle protobuf](rpc/v2/rpc_v2.proto) uses the
`cirnet.hardware.v2` package. The published Python profile also served the
legacy `netcircuit.hardware.v2` route and retried it after `UNIMPLEMENTED`.

The deprecated `experiment.proto`, `instrument.proto`, and `station.proto`
resources preserve their original v1 namespace for legacy serialized and source
compatibility. Lifecycle code generation uses the canonical protobuf. The
[legacy v2 protobuf](../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto) supplies
the descriptor parity test. The [compatibility archive](../../docs/history/compatibility/2026-10-16/README.md)
preserves its provenance.
