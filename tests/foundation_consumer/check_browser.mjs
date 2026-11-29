import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { pathToFileURL } from 'node:url'
import { resolve } from 'node:path'

const [input, browser = resolve(import.meta.dirname, '../../contracts/browser')] = process.argv.slice(2)
assert.ok(input, 'Supply the exchange JSON from the Rust qualification consumer')
const { CircuitGraphV13 } = await import(pathToFileURL(resolve(browser, 'generated/validators.structural.js')))
const graph = JSON.parse(await readFile(resolve(input), 'utf8'))
assert.ok(CircuitGraphV13(graph), JSON.stringify(CircuitGraphV13.errors))
assert.equal(graph.instances[0].placements[0].position_nm[0], '9007199254740993')
assert.equal(graph.memory[0].words[1], 'ffffffffffffffff')

const mutations = [
  graph => { graph.instances[0].ports.push(graph.instances[0].ports[0]) },
  graph => { graph.nets[0].terminals[0].port = 'missing' },
  graph => { graph.memory[0].word_bits = 63 },
  graph => { graph.instances[0].placements[0].position_nm[0] = '9223372036854775808' },
  graph => { graph.physical.mounts[0].contacts[0].contact = 'missing' },
  graph => { graph.provenance.resources = graph.provenance.resources.filter(row => row.id !== graph.provenance.assembly_id) },
]
for (const mutate of mutations) {
  const candidate = structuredClone(graph)
  mutate(candidate)
  assert.equal(CircuitGraphV13(candidate), false)
  assert.equal(CircuitGraphV13.errors?.[0]?.keyword, 'circuitGraphInvariant')
}
console.log('CircuitGraph 1.3 generated validator matched the integrated graph and rejected six reference and precision mutations')
