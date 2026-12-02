# Physical Lab contracts 1.0

The [canonical Lab 1.0 schema](../lab/lab.schema.json) uses JSON Schema 2020-12. `DetectedTopologyGraph` preserves wiring mistakes and opaque or ambiguous observations. Safety, topology, functional verification and execution decisions have separate results. `InstrumentationExecutionPlan` routes lab endpoints only. Lab 1.0 is versioned independently of [Assignment 3.0 and its CircuitGraph 1.3 references](../../docs/en/assignment.md). See the [Physical Lab guide](../../docs/en/api/physical-lab.md).

examples/v1-target-capabilities.json is a DESIGN TARGET, available=false, not runtime hardware evidence. Runtime channel/support/slot counts come from actual drivers/profiles. No electrical values are invented.

The current [FPGA proposal mapping](https://github.com/cirnetlab/cirnet-remote/blob/295797c/docs/architecture/fpga-contract-conformance.md)
distinguishes the implemented InstrumentationExecutionPlan from the historical
PhysicalExecutionPlan name, the proposed board image, and independent open
ABI/freshness/hardware gates. NCAP v1 runtime production and sampled-v2 helpers
remain distinct; this mapping does not enable a physical driver.
