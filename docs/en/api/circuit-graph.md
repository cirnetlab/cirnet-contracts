# Circuit Graph contract

English · [Tiếng Việt](../../vi/api/circuit-graph.md)

[Documentation index](../index.md)

## CircuitGraph 1.3 exchange

Use `CircuitGraphV13` for new independent circuit exchange. Its schema ID is
`https://cirnet.local/contracts/circuit/1.3/schema.json`. Rust exposes
`circuit_graph::CircuitGraphV13`, and the SDK exposes the generated DTO and
validator from `@cirnet/contracts/dto` and
`@cirnet/contracts/validators.structural`. The schema defines wire shape.
Native and SDK graph validators also check references, identity uniqueness,
hierarchies, memory depth and width, and physical bindings. Existing API,
assignment, simulation and hardware profiles retain their published schema
references. [CircuitGraph 1.3 schema](../../../contracts/circuit/circuit-v1.3.schema.json)

On 2026-12-01 the project owner approved retiring CircuitGraph 1.0–1.2 from
the development product as feature-preserving replacements pass verification.
CircuitGraph 1.3 is the exchange target. Keep the earlier formats available
through the qualified Foundation, historical Git revisions and the approved
offline conversion path. Active consumers still undergoing migration retain
their current graph support.

Use a caller-assigned circuit ID. Native provenance carries the project ID,
the schematic ID, an optional assembly ID, the source manifest digest and
the scoped resource digests. Instance, library, schematic and physical IDs
are scoped to their owners. Logical nets connect declared ports and points.
An exchange terminal belongs to at most one net. Legacy edges retain their
precise direction and metadata inside a net. Passive ports and native nets
carry no inferred drivers. Sheet ancestry, point membership, buses and
multi-unit placements retain their authored identities.

Coordinates in `position_nm` are signed 64-bit decimal strings. Electrical
parameters carry exact JSON number spellings as strings. Authored memory and
control words use lowercase hexadecimal strings. Physical positions and
transforms use binary64 millimetres and right-handed XYZW quaternions.
Fields ending in `_json` carry JSON objects as text so that a browser can
retain extension values beyond JavaScript numeric precision. The Rust exchange
reader and CLI accept up to 16 MiB, 20,000 instances and 100,000 nets.
Per-array bounds are specified in the schema.

The optional `physical.links` collection represents wires with at least one
component port. A port endpoint selects an assembly instance and a declared
port of its referenced schematic instance. A contact endpoint selects an
explicit board instance and contact. Board-to-board jumpers retain their
existing shape. The optional `terminal_ports` list maps package terminal IDs
to logical ports using the selected native component variant. Mounted bonds
require explicit terminal mappings. The projection adapter reads links from the namespaced
`cirnet.physical-links.v1` assembly property. The owner must validate links
against the coherent projected resource set before using them. Writers that
emit links require a reader that supports this extension. Older strict readers
reject the extra field.

### Historical migration

Run the native command with the original JSON on standard input.

~~~sh
cirnet-contracts migrate-circuit CONTRACTS_ROOT < legacy.json > exchange.json
cirnet-contracts validate CONTRACTS_ROOT CircuitGraphV13 structural < exchange.json
~~~

The migrator validates the selected 1.0, 1.1 or 1.2 source profile before
grouping edges into nets. The CLI emits the graph to standard output and
reports structured status on standard error. The Rust migration result
borrows the exact source bytes and records their SHA-256. It distinguishes
complete, context-required and preserved conversions. Invalid input,
unsupported versions and ambiguous identities or endpoints return typed
errors. Retain the source file if the original spelling or byte identity
matters.

Supply `LegacyContext` to resolve a selected catalog revision, aliases,
authoring defaults, parameter precedence and persistent controls. Unknown
values and explicit nulls remain in the opaque authored properties. Port
width and direction require evidence from the selected catalog. Select the
historical board coordinate convention explicitly to apply 2.54 mm per
0.13 world units. Its right-handed basis maps `[x,y,z]` to `[x,-z,y]`, and
flexible-body Euler angles compose in YXZ order. A mounted part additionally
requires exact board contacts and part, package and profile revisions.
Unresolved or nonrepresentable geometry keeps its source data and a diagnostic.
`legacy_native_id` uses reversible UTF-8 hex for portable IDs up to 62 bytes.
Supply explicit, injective bindings for longer identities.

### Project interoperability

Use the private `cirnet-contracts-format-projection` crate for the selected
portable Format Core 0.2.0 API. Feed the adapter a coherent manifest, its
exact content revision, selected document bytes and resource revision
tokens. Project Manager can supply those observations through
`read_projection_context`. The adapter checks byte tokens and revalidates
scoped engineering references with Format Core. It retains native contact
nodes and flexible leads as authored placement intent. Constraints, joints
and configuration-specific placements remain in the pinned native assembly
and produce a diagnostic when present.

`plan_schematic_import` accepts a caller-provided authored schematic layout.
It maps supported nets, memory and persistent settings, verifies exact
component revisions for native inputs, and requires explicit instance
bindings for historical inputs. It yields Format-validated bytes and retains
the original exchange source. Apply the plan through the project's validated
transaction so dependent assemblies and current revision tokens are checked.
Placement changes, physical modeling and opaque extensions require a domain
edit. [Standalone qualification consumer](../../../tests/foundation_consumer/tests/integration.rs)

Interface can adopt the DTO for import preview and stale-revision feedback.
Remote owns versioned route selection and publication. Simulator and Hardware
require independent supported profiles, execution decisions and authorization
from their current owners. Measurements, observed wiring and runtime stimuli
remain outside authored circuit exchange.

## Historical versions

[CircuitGraph](../../../contracts/circuit/legacy/circuit.schema.json) represents application-level logical intent. The 1.0 shape requires `schema_version`, `circuit_id`, `modules` and `connections`. The following is a minimal structural example.

~~~json
{"schema_version":"1.0","circuit_id":"empty","modules":[],"connections":[]}
~~~

Keep FPGA register addresses, Linux SPI paths and raw switching-fabric addresses out of the graph. The Hardware Service owns translation to hardware operations. Breaking schema changes require a new schema version and consumer updates.

The same schema reads 1.1 rigid physical mounting through the [module schema](../../../contracts/circuit/legacy/module.schema.json). The additive [1.2 schema](../../../contracts/circuit/legacy/circuit-v1.2.schema.json) supports flexible assemblies and pinned free physical descriptors. `AnySupportedCircuitGraph` selects the supported legacy or 1.2 shape. Legacy 1.0 and 1.1 readers keep their frozen version boundary. See [component placement](https://github.com/cirnetlab/cirnet-remote/blob/master/docs/en/architecture/component-placement.md) and [flexible placement](../../../contracts/design/flexible-placement.md) for persistence and API behavior.

## Legacy editor fields

Modules may include `position: {x,y,z}` in Three world coordinates, with Y as elevation and XZ as the work surface. The optional `rotation` is in degrees around world Y. These presentation fields do not change electrical meaning. The extensible module schema already permitted rotation. It gained an explicit numeric definition without changing graph version 1.0.

A [connection](../../../contracts/circuit/legacy/connection.schema.json) has named endpoints.

~~~json
{"source":"moduleID.portID","destination":"moduleID.portID"}
~~~

Editor commands use ports from the [device catalog](../../../contracts/catalog/editor/components.json). They reject incompatible directions or widths, duplicate edges and additional input drivers. Fanout is permitted. Passive terminals use `inout`. Backend and simulator code analyze electrical nets. Deleting a module removes incident edges, and moving or rotating a module preserves endpoint IDs.

Local import rejects duplicate module IDs, dangling module references, nonfinite geometry and malformed local memory images. Unknown component types and port names survive import. Fallback visuals and Inspector expose them without inventing mappings. Structural acceptance by schema or API does not establish electrical correctness or execution support. See the [original graph reference](../../../contracts/circuit/README.md) and the [rigid mounting example](../../../tests/fixtures/circuit/physical-hc08-led.json).
