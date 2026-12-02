# Verify CIRNET Contracts

[Tiếng Việt](../vi/verification.md) · [Documentation](index.md)

## Allocate a session

Set `CIRNET_ARTIFACTS_DIR` to an absolute directory outside all participating checkouts, worktrees and Git directories. The Node allocator creates an owned session there. Set `CIRNET_ARTIFACTS_CONTEXT` with the session owner and all participating roots for multi-repository verification. See the [allocator guide](../../packages/artifact-paths/README.md).

## Run checks

Run `cargo fmt --all --check`, `cargo test --locked` and the SDK regression suite from the [native build guide](native.md). The Windows workflow verifies the native package, the crate, the RPC descriptor and the generated npm package. From the checkout root, it packs the development allocator with `npm pack ./packages/artifact-paths --ignore-scripts --pack-destination <sdk-output>`. The system candidate additionally builds against the exact Remote export and records the Contracts source, manifest and crate digests.

Use the resource alias checker before bundling. It verifies the distributed copies against the authoritative source files.

~~~sh
node tools/resource-layout.mjs --check
~~~

Run `cargo test --locked --test hardware_v2_parity` to compare the canonical
descriptor with the [legacy v2 fixture](../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto).
The package verifier checks that the crate includes this build input, the
runtime exposes the canonical descriptor, and the historical records stay
outside both artifacts.

## Qualify the exchange adapter

The [Foundation Baseline](foundation-baseline.md) describes the pinned
integration workflow, supported profiles and artifact provenance.

Build the default Contracts crate from its repository root. Run the separate
adapter manifest when testing Format Core projection. The private adapter
selects Format Core 0.2.0 at
`9da9a3fdf37ba757b34146d81cc7c1666ec8bf87` with default features disabled.
Its lockfile records the selected revision. If the exact Git object is
missing offline, use scratch copies of the participating sources and select
the verified local Format checkout in both the adapter and Project Manager.

The standalone consumer expects Project Manager as a sibling checkout. Set
`CIRNET_INTEGRATED_GRAPH` to a new output path to export its 1.3 graph.

~~~sh
cargo test --locked --manifest-path tests/foundation_consumer/Cargo.toml
node tests/foundation_consumer/check_browser.mjs "$CIRNET_INTEGRATED_GRAPH"
~~~

The native workflow checks the signed 64-bit coordinate strings, 64-bit
memory words, mixed revisions and authored placement. The browser check
uses the generated structural validator and mutates the same graph. See
[the exchange profile](api/circuit-graph.md#circuitgraph-13-exchange).

## Verify compatibility against frozen reference outcomes

From the Contracts checkout, use Windows PowerShell 7, CPython 3.14.4 x64 and the pinned Rust toolchain. Allocate and export a fresh `CIRNET_ARTIFACTS_SESSION`, then run the same parity check as the Windows workflow.

~~~powershell
./tools/test-native-parity.ps1
~~~

For an offline run, supply a local `-Wheelhouse <path>` with the locked third-party wheels. Point `CARGO_HOME` to a cache populated with the locked Rust crates and set `CARGO_NET_OFFLINE=true` in the build environment.

The 146 cases cover validation profiles, numeric boundaries, NCAP decoding and errors, canonical NCAP re-encoding and frame timing, and the Hardware RPC descriptor. The [verification fixtures](../../tests/fixtures/README.md) contain the expected outcomes from Contracts 0.1.2 and their provenance. Inspect `native-parity/inputs.json` in the session for fixture and binding digests. The runner alone enables `python-tests` for this comparison.

## Check the development allocator

The Windows workflow also runs the Node allocator and Python bridge tests. Set `ALLOCATOR_TEST_SOURCE` to the Contracts checkout, `ALLOCATOR_TEST_SCRATCH` to a directory in the owned session and `PYTHONPATH` to the absolute `packages/artifact-paths` directory to run these checks locally:

~~~powershell
node --test packages/artifact-paths/test/artifact-paths.test.mjs
python -B -m unittest discover -s packages/artifact-paths/test -p test_python_bridge.py
~~~

## Repository-wide layout verification

The local candidate is based on `ea36339ffc6287a9619956a3a98698882d624d17`.
Verification used Windows x64, Rust 1.99.1 and Node 26.12.1.

| Status | Evidence |
| --- | --- |
| PASS | `cargo build --offline --locked --release`, strict Clippy, Rustdoc, 44 default Rust tests and six generator tests. All 50 pre-change test names remain discoverable. |
| PASS | `node tools/resource-layout.mjs --check` verified 41 aliases. The native bundle kept 61 resource paths, including the original runtime manifest. The Hardware RPC descriptor was byte-identical. |
| PASS | Repeated generation produced 49 artifacts. Only the path-sensitive source fingerprint changed. The SDK built from the packaged crate and checked-in OpenAPI matched the baseline npm archive byte for byte. |
| PASS | The adapter, standalone projection and import consumer, and browser mutation checks passed with the local Format Core checkout at `96be1206534e337b2b05f7942aeb2474a3a56cf6`. |
| BLOCKED | Offline Cargo lacked the exact Format Git object and `indoc 2.0.8` for the optional PyO3 binding. |
| NOT_RUN | Additional platforms, a fresh Remote OpenAPI handoff and comprehensive performance qualification. |

[Repository paths and compatibility](contract-reference.md)

## Structural consolidation evidence

The baseline was Contracts `38ab976d32b3a670965ebb5d0bcc5e01fc4c4b0c`.
Local Windows x64 verification used Rust 1.99.1 and Node 26.12.1.

| Status | Check |
| --- | --- |
| PASS | Locked release, strict Clippy, Rustdoc and 44 default Rust tests. Existing test names were preserved. |
| PASS | Six generator tests including legacy layout equivalence and prevention of duplicate fixture sources. The baseline and candidate produced 49 files at identical paths. Forty-eight were byte-identical. |
| PASS | The public-schema and normalized OpenAPI fingerprints remained unchanged. The canonical-source fingerprint changed from `8e6960a182729e34179503401493a8c39982b73f1f28e53d21b22428e942618b` to `3257bcbb7b70c365dfc14823cb3b8d58c569068e0818933429f45c0e548c303d` because the semantics input moved. |
| PASS | The adapter and standalone consumer used the local Format Core checkout at `96be1206534e337b2b05f7942aeb2474a3a56cf6` and Project Manager at `3c1bdc29780d748dfd64ec819a203679fc27c0f7`. The generated browser validator accepted the projection and rejected six mutations. |
| PASS | The Windows native bundle and Rust crate passed their package verifier. SDKs generated from the checkout and from the packaged crate were byte-identical to the sealed SDK baseline when using the checked-in OpenAPI handoff. |
| PASS | All 20 allocator tests and three Python bridge tests passed. |
| BLOCKED | The locked Python parity wheels installed offline. Cargo lacked the optional Rust dependency `indoc 2.0.8` and could not build the PyO3 test binding offline. |
| BLOCKED | The adapter's exact Git source could not be resolved by the offline Cargo cache. |
| NOT_RUN | Fresh release qualification on other operating systems and a new Remote handoff. |

Find the retained resource paths, version support and before/after layout in
the [contract reference](contract-reference.md).

## Inspect and clean up

Keep raw output in the external session. Inspect the manifest and test logs and record approved summaries with the exact artifact identity. When finished, remove the owned session using `node packages/artifact-paths/artifact-paths.mjs --cleanup <session>`.

## Local development storage

Set `CIRNET_LOCAL_STORAGE_ROOT` to an existing external local directory to allocate by canonical GitHub identity. The parent is selected from the explicit directory, `CIRNET_ARTIFACTS_DIR`, the configured repository namespace, then OS temporary storage. The configured root is validated even with an explicit override. A configured parent and inherited session must agree. Linked worktrees share a namespace and have separate session ownership.
