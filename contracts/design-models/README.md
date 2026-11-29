# Editor descriptors and instance properties

Versioned flexible assemblies and generic component properties are described in
[`flexible-placement.md`](flexible-placement.md). Graph 1.2 and its opt-in API
coexist with the unchanged legacy graph and rigid mounting contracts below.

Signal domains and typed local dispatch are described in
[`signal-domains-and-simulation.md`](https://github.com/cirnetlab/cirnet-remote/blob/295797c/docs/architecture/signal-domains-and-simulation.md).
The [catalog generator](../../docs/en/catalog.md) refreshes the shared port-domain
projection. It preserves saved graph versions and unknown metadata. A port-domain
declaration describes connectivity, while execution requires a registered model.
The event scheduling budget may reach 1,000,000; digital capture remains bounded
to 100,000 observations. Excess capture changes raise `CAPTURE_LIMIT`, with no
partial/truncated capture returned (the Hardware Service reports `UNEXECUTABLE`).

The canonical library is [`device-library/parts/physical-parts.json`](../../device-library/parts/physical-parts.json).
Run the [native catalog generator](../../docs/en/catalog.md) after changing it. The generated
[`editorParts.json`](../browser/data/editorParts.json) contains the editor descriptor: identity and
revision, short label/function, package/footprint, pin IDs and roles, polarity,
and property parameters/defaults. Development provenance and optional execution
profiles remain in the full registry snapshots. Rendering, placement, mounting
and property editing do not require an execution profile.

Optional `package.shape` is the versioned procedural-solid definition:
`PackageShapeV1`, `PackageLeadExitV1` and `PackageLeadSectionV1` generate browser
DTOs/validators and Python models from `package-shape.schema.json`. Body-local
exits, finite interior embed and actual round/rectangular/stamped sections drive
all render paths. `bodyMm` remains the package envelope, not seated height.
Geometry changes create new descriptor revisions while `historicalParts` and
old mechanical profiles remain resolvable; opening a file never selects a newer
shape. Generic capacitor source pitch 2.50 mm and chosen model pitch 2.54 mm are
recorded separately; this is not a universal package rounding rule.

R/C instances describe configurable generic components. Historical definition
and package IDs remain stable for saved mounting bindings; editing a value does
not assert that a particular manufacturer's fixed SKU has changed its ratings.
Changing R/W/tolerance/C/V does not change the package, pin identity or footprint.
These values are design properties, not measurements or hardware commands.

| Type | Canonical numeric property | Unit | Accepted range | New-instance default |
|---|---|---|---|---|
| `RESISTOR_AXIAL` | `resistanceOhms` | Ω | 0.1–1,000,000,000 | 330 |
| `RESISTOR_AXIAL` | `powerWatts` | W | 0.001–100 | 0.25 |
| `RESISTOR_AXIAL` | `tolerancePercent` | % | 0.001–20 | 1 |
| Both capacitor types | `capacitanceFarads` | F | 1e-12–1 | ceramic 1e-7; electrolytic 47e-6 |
| Both capacitor types | `voltageRatingVolts` | V | 0.1–10,000 | ceramic 50; electrolytic 25 |

The property form converts engineering units to numeric SI values before saving.
Empty fields, strings in stored canonical fields, booleans, NaN, infinity and
out-of-range values are rejected. Older instances may omit newly added fields
and resolve them from descriptor defaults. Each edited instance owns its own
property values. Unknown legacy metadata remains preserved.

The historical Python release supplied semantic property validation and
explicit migration. Only `RESISTOR_AXIAL.properties.resistance_ohm` is migrated
to `resistanceOhms`; an existing canonical value takes precedence and the old key
is removed from the normalized copy. The historical typed API model, Web file/store boundaries and virtual compiler
entry apply that migration. The renderer reads
the canonical spelling. No migration changes module IDs, part/package revisions,
mount contacts, endpoints, connections or wire metadata. The mounted legacy
fixture is `fixtures/legacy-component-properties.json`.

Five-band resistor paint uses three exact digits, a multiplier and a separate
tolerance band. 220 Ω = 220×10⁰, 1 kΩ = 100×10¹, 4.7 kΩ = 470×10¹ and
100 kΩ = 100×10³. A value requiring more than three significant digits, an
unsupported multiplier or an unsupported tolerance color keeps its design value
and reports that it cannot be painted exactly. Values are never silently rounded
to fit a color code. Zero ohms is rejected; a jumper needs its own component.

Current native validation lives in [design.rs](../../src/validation/design.rs).
The explicit 1.3 migration and caller-selected alias rules live in
[migration.rs](../../src/circuit_graph/migration.rs).

## Historical execution presentation

The former Python runtime adapted the full registry to the simulator. Declared profiles are preserved. A missing profile becomes explicitly
unavailable and produces `UNSUPPORTED`/unknown pin values instead of invented
electrical behavior. This data adapter adds no solver and does not replace
HardwareStation, safety checks, hardware profiles or the execution compiler.

The existing `/api/circuits/physical-preview` endpoint and the generic Web
`ExecutionPresentationResult` use the same presentation shape:

```json
{
  "device_states": { "D1": { "state": "ON" } },
  "pin_values": { "D1.A": 1 },
  "diagnostics": []
}
```

Device state may include a reason and reported values; `model` is optional. The
renderer consumes supplied states and never calculates a current, voltage or
truth table. The function adapter type in
[Interface's presentation adapter](https://github.com/cirnetlab/cirnet-interface/blob/cad092eb95e27a2d348f65f605b1e70b2f428970/src/services/execution/presentation.ts) permits a result provider to
feed that shape into the existing renderer. Physical execution continues through
the established validation/compiler, Hardware Service and HardwareStation path;
raw CircuitGraph is not an FPGA register command.
