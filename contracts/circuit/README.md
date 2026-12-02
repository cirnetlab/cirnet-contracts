# Circuit Graph Contract

| Schema resource | Use |
| --- | --- |
| [CircuitGraph 1.3](circuit-v1.3.schema.json) | Canonical circuit exchange |
| [Memory Image 1.0](memory-image.schema.json) | Independent memory image format |

The published filenames are also native bundle resource paths. See the
[CircuitGraph guide](../../docs/en/api/circuit-graph.md) for wire types,
the optional Format adapter and offline recovery of retired graph formats.

The Circuit Graph describes logical intent only. It must never contain FPGA register addresses, Linux SPI paths, or raw switching-fabric addresses. Hardware translation belongs to the Hardware Service.

Breaking schema changes require a new schema version and consumer updates.

[Historical editor reference](https://github.com/cirnetlab/cirnet-contracts/blob/7ada957fc3232016a572ec67da93858bfe872da5/contracts/circuit/README.md#phase-2-editor-fields)
