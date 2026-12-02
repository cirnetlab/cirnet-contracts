import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { execFileSync, spawnSync } from 'node:child_process'
import { readFile, readdir } from 'node:fs/promises'
import { basename, join, resolve } from 'node:path'

const manifestName = 'contracts-native-manifest.json'
const binaryName = 'bin/cirnet-contracts.exe'
const root = resolve(process.argv[2] ?? '')
const crate = process.argv[3]
if (process.argv.length < 3 || process.argv.length > 4) throw Error('Usage: node tools/check-native-package.mjs <bundle> [crate]')

async function inventory(directory, prefix = '') {
  const files = []
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const path = prefix + entry.name
    if (entry.isDirectory()) files.push(...await inventory(join(directory, entry.name), path + '/'))
    else if (entry.isFile()) files.push(path)
    else throw Error('Unexpected packaged entry: ' + path)
  }
  return files
}

const manifest = JSON.parse(await readFile(join(root, manifestName), 'utf8'))
assert.equal(manifest.schemaVersion, 1)
assert.equal(manifest.component, 'cirnet-contracts')
assert.equal(manifest.target, 'x86_64-pc-windows-msvc')
assert.equal(manifest.crt, 'static')
assert.match(manifest.sourceSha256, /^[0-9a-f]{64}$/)
if (manifest.revision !== null) assert.match(manifest.revision, /^[0-9a-f]{40}$/)
assert.match(manifest.version, /^\d+\.\d+\.\d+-dev\.\d+$/)
assert.match(manifest.cargoLockSha256, /^[0-9a-f]{64}$/)
assert.match(manifest.rustc, /release: \d+\.\d+\.\d+/)
assert.match(manifest.cargo, /^cargo \d+\.\d+\.\d+/)
assert.equal(manifest.crate.filename, `cirnet-contracts-native-${manifest.version}.crate`)
assert(Number.isSafeInteger(manifest.crate.size) && manifest.crate.size > 0)
assert.match(manifest.crate.sha256, /^[0-9a-f]{64}$/)
if (crate) {
  const bytes = await readFile(crate)
  assert.equal(basename(crate), manifest.crate.filename)
  assert.equal(bytes.length, manifest.crate.size)
  assert.equal(createHash('sha256').update(bytes).digest('hex'), manifest.crate.sha256)
  const members = execFileSync('tar', ['-tzf', '-'], { input: bytes, encoding: 'utf8', windowsHide: true }).trim().split(/\r?\n/)
  assert(members.length > 1)
  assert(!members.some(path => /\.(py|pyc|pyd|whl)$|(^|\/)node_modules\//i.test(path)))
  const crateRoot = basename(crate, '.crate') + '/'
  assert(members.includes(crateRoot + 'tests/fixtures/rpc/legacy-v2/rpc_v2.proto'), 'Missing RPC parity fixture')
  assert(!members.some(path => path.startsWith(crateRoot + 'docs/history/') ||
    path.startsWith(crateRoot + 'contracts/compatibility/') ||
    path.startsWith(crateRoot + 'contracts/catalog-source/') ||
    path.startsWith(crateRoot + 'contracts/hardware/rpc/legacy/')), 'Historical compatibility files in crate')
}

const paths = manifest.files.map(file => file.path)
assert.deepEqual((await inventory(root)).sort(), [...paths, manifestName].sort())
assert(!paths.some(path => path.startsWith('resources/contracts/compatibility/')))
assert(!paths.some(path => path.startsWith('resources/contracts/circuit/legacy/')))
assert(!paths.some(path => path.startsWith('resources/contracts/catalog-source/')), 'Historical catalog mirror in runtime bundle')
assert(!paths.some(path => path.startsWith('resources/contracts/hardware/rpc/legacy/')), 'Retired Hardware RPC v1 sources in runtime bundle')
const licensing = ['LICENSE', 'LICENSING.md', 'LICENSES/GPL-3.0.txt', 'LICENSES/Apache-2.0.txt']
for (const required of [binaryName, ...licensing, 'resources/contracts/manifest.json', 'resources/contracts/api/openapi.json', 'resources/contracts/profiles.json']) {
  assert(paths.includes(required), 'Missing packaged file: ' + required)
}
for (const { path, size, sha256 } of manifest.files) {
  assert(path === binaryName || licensing.includes(path) || /^resources\/(?:contracts|device-library)\/(?:[a-zA-Z0-9_.-]+\/)*[a-zA-Z0-9_.-]+\.(?:json|proto)$/.test(path))
  assert(!path.split('/').some(part => part === '.' || part === '..' || part === 'fixtures'))
  const bytes = await readFile(join(root, path))
  assert.equal(bytes.length, size, path)
  assert.equal(createHash('sha256').update(bytes).digest('hex'), sha256, path)
}

const binary = join(root, binaryName)
const options = { cwd: root, windowsHide: true, timeout: 20_000 }
const health = { status: 'ok', service: 'cirnet-api', hardware_mode: 'simulation' }
const validate = ['validate', join(root, 'resources'), 'HealthResponse', 'transport']
assert.deepEqual(JSON.parse(execFileSync(binary, validate, { ...options, input: JSON.stringify(health) })), health)
const invalid = spawnSync(binary, validate, { ...options, input: '{"status":false}', encoding: 'utf8' })
assert.equal(invalid.status, 2, invalid.stderr)
assert.equal(typeof JSON.parse(invalid.stderr), 'object')

const graph = {
  schema_version: '1.3', circuit_id: 'installed-canonical',
  provenance: {
    kind: 'native', project_id: 'installed', schematic_id: 'main',
    manifest_sha256: 'a'.repeat(64), resources: [{id: 'main', kind: 'schematic', sha256: 'b'.repeat(64)}],
  },
  instances: [], nets: [],
}
const validateGraph = ['validate', join(root, 'resources'), 'CircuitGraphV13', 'transport']
assert.deepEqual(JSON.parse(execFileSync(binary, validateGraph, { ...options, input: JSON.stringify(graph) })), graph)
for (const version of ['1.0', '1.1', '1.2']) {
  const input = JSON.stringify({ schema_version: version, circuit_id: graph.circuit_id, modules: [], connections: [] })
  assert.equal(spawnSync(binary, validateGraph, { ...options, input }).status, 2, version)
}

const canonical = execFileSync(binary, ['descriptor'], options)
assert(canonical.includes(Buffer.from('cirnet.hardware.v2')))
assert.equal(createHash('sha256').update(canonical).digest('hex'), manifest.rpcDescriptorSha256)
const retired = spawnSync(binary, ['descriptor', 'legacy'], options)
assert.equal(retired.status, 1)
assert.equal(retired.stdout.length, 0)
console.log('CONTRACTS_NATIVE_PACKAGE_OK ' + manifest.version + ' ' + manifest.files.length + ' files')
