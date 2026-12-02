# Hardware RPC 2.0

English · [Tiếng Việt](../vi/hardware-rpc.md)

[Documentation index](index.md)

The [v2 protobuf](../../contracts/hardware/rpc/v2/rpc_v2.proto) defines the current lifecycle wire contract. The native profile serves and calls `cirnet.hardware.v2`. The published Python profile also registered `netcircuit.hardware.v2` and retried the legacy route after `UNIMPLEMENTED`. The [legacy v2 protobuf](../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto) is a descriptor parity fixture. Lifecycle RPC, the private Hardware and Remote Simulator Preview service, and the Hardware-to-Simulator worker framing have independent versions. The v1 `experiment.proto`, `instrument.proto` and `station.proto` preserve their original namespace as historical inputs. See [resource identities](../../contracts/hardware/README.md) and the [compatibility archive](../history/compatibility/pre-w1-post-w7/README.md).

`InstrumentationExecutionPlan` and `ExecutionDecision` align with Physical Lab 1.0. `StartExecution` accepts station and experiment identity. `ConfigureVirtualCircuit` is virtual-only and physical stations refuse it. The service uses the stable error enum. Handlers validate ownership, state and domain payloads. Consumers validate domain JSON results. Remote calls Hardware over local-only loopback or Unix sockets where supported. Raw register writes are outside this API.

The locked native build compiles the canonical proto and embeds the canonical descriptor. From the checkout, use the native binary to write that descriptor into an owned external session.

~~~sh
cirnet-contracts descriptor > "$CIRNET_ARTIFACTS_SESSION/rpc-v2.pb"
~~~

`ReadCapture` places bounded digital NCAP v1 bytes in `OperationReply.capture_payload` field 5. `result_json` carries availability, count and duration without samples. Remote decodes and validates binary and descriptor consistency before CaptureStore persistence. A capture of 100,000 events stays below default gRPC receive limits because signal names occur once in the bounded header. Unavailable capture has no binary payload. Malformed driver samples fail explicitly. Malformed wire metadata or binary produces `PROTOCOL_MISMATCH`. Use both local processes built from matching bindings. An older inline-JSON producer and a consumer expecting binary capture are incompatible. See the [original RPC notes](../../contracts/hardware/rpc/v2/README.md) and [NCAP layout](../../contracts/capture/README.md).
