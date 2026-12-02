# Device Library

Declarative metadata for virtual and physical devices.

This folder separates legacy logical editor tools from selected physical parts. Physical pin numbers, package dimensions, lead profiles, internal contacts and model support are recorded for exact variants with source documents.

The source files here are the editable device catalog authority. The native
generator reads this directory and writes the runtime catalog and browser
projections. The [former Python package mirror](https://github.com/cirnetlab/cirnet-contracts/tree/7406fb9/contracts/catalog-source)
is preserved in Git history.

## Phase 2 functional editor catalog

`editor/components.json` retains the legacy functional/visual definitions and adds the `LABEL` authoring type. Its named logical ports and arbitrary visual dimensions retain their existing meaning. The legacy `74HC08` has twelve A1/B1/Y1… ports, `LED` has `IN`, switches are ideal sources, and `POWER_SUPPLY` remains the original visual instrument. Adder/Multiplier have no part number and cannot mount; Memory retains its separate local `memory-image/1.0` contract.

Breadboards retain no logical ports but reference the canonical editor topology in `contracts/catalog/mechanics/breadboards.json`: explicit five-hole terminal nodes and continuous rail rows. The 100 model is a dual bus strip. These virtual contacts are separate from station routing resources. Rails have no intrinsic voltage. The [SDK verification suite](../../docs/en/native.md#generate-and-verify-the-sdk) checks the projected web topology.

`parts/physical-parts.json` is the canonical versioned registry for exact and generic physical descriptors; see [physical part support and sources](parts/README.md). It separates current `parts` from immutable `historicalParts`, defining physical pins independently of logical ports and meshes. The separate `SN74HC08N`, `LED_LTL307EE` and `DC_SUPPLY` editor types require explicit power/return wiring; opening a legacy file does not silently convert it. Use the generator's reported counts instead of a historical catalog total.

Use the [native catalog generator](../../docs/en/catalog.md) after changing either source. It validates the registry, appends physical editor entries to the retained functional and visual definitions, and writes the catalog, parts and signal-domain projections. Do not edit generated snapshots independently. Catalog placement support is separate from each part's declared simulation support. [CircuitGraph 1.3](../../docs/en/api/circuit-graph.md) defines physical exchange. The [historical placement specification](../design/flexible-placement.md) records automatic geometry, exact revision lookup and explicit rebuild semantics for Graph 1.2.
