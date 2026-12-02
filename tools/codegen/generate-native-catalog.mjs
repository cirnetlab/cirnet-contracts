import { createHash } from 'node:crypto'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { isAbsolute, join } from 'node:path'

const [root, output] = process.argv.slice(2)
if (!isAbsolute(root ?? '') || !isAbsolute(output ?? '')) {
  throw new Error('Use absolute Contracts and output directories.')
}

const runtime = process.env.CIRNET_CONTRACTS_ROOT ?? root
const data = async (directory, name) => JSON.parse(await readFile(join(directory, name), 'utf8'))
const catalogs = join(runtime, 'contracts', 'design-models')
const mechanicsSource = join(root, 'contracts', 'catalog', 'mechanics')
const [signalCatalog, physicalCatalog, boardCatalog, flexibleCatalog] = await Promise.all([
  data(catalogs, 'signal-port-catalog.json'), data(catalogs, 'physical-parts.v1.json'),
  data(mechanicsSource, 'breadboards.json'), data(mechanicsSource, 'flexible-mechanics.json'),
])
const parts = new Map(physicalCatalog.parts.map(part => [part.editorType, part]))
const profiles = new Map(flexibleCatalog.profiles.map(profile =>
  [JSON.stringify([profile.packageId, profile.packageRevision]), profile]))
const identifier = (value, context) => {
  if (!/^[A-Za-z0-9][A-Za-z0-9_.-]{0,127}$/.test(value)) throw new Error(`Invalid ${context}: ${value}`)
  return value
}
const boardIdentifier = value => identifier(value.replaceAll('_', '_u').replaceAll(':', '_c'), 'board identifier')
const revision = value => identifier('r' + value, 'catalog revision')
const libraryId = 'cirnet-standard'
const version = 'r1'
const variantId = 'standard'
const mmToNm = value => Math.round(value * 1_000_000)
const symbols = [], footprints = [], components = [], packages = [], ports = [], controls = [], mechanics = []
const seen = new Set()
const bindings = []

for (const entry of signalCatalog.components) {
  const part = parts.get(entry.type)
  const component = identifier(part?.id ?? entry.type, 'component ID')
  const componentRevision = part ? revision(part.revision) : version
  if (seen.has(component)) throw new Error(`Duplicate component ID: ${component}`)
  seen.add(component)
  const sourcePins = entry.ports.map(port => {
    const physicalPin = part?.package.pins.find(pin => pin.id === port.id) ??
      part?.package.pins.find(pin => pin.logicalPort === port.id)
    if (part && !physicalPin) throw new Error(`Missing terminal for ${entry.type}.${port.id}`)
    return { port, physicalPin }
  })
  const pinIds = sourcePins.map(({ port }) => identifier(port.id, 'logical pin'))
  const pins = sourcePins.map(({ port, physicalPin }) => ({
    id: port.id,
    name: physicalPin?.name ?? port.id,
    function: { input: 'input', output: 'output', inout: 'bidirectional' }[port.direction],
  }))
  if (pins.some(pin => !pin.function)) throw new Error(`Invalid pin direction: ${entry.type}`)
  symbols.push({
    id: component,
    units: [{
      id: 'main',
      pins: sourcePins.map(({ port, physicalPin }, index) => ({
        id: port.id,
        at_nm: physicalPin ? [mmToNm(physicalPin.positionMm.x), mmToNm(physicalPin.positionMm.z)] :
          [port.direction === 'output' ? 5_080_000 : -5_080_000, index * 2_540_000],
      })),
    }],
  })
  const variant = {
    id: variantId,
    units: [{ symbol: component, unit: 'main', pins: pinIds.map(pin => ({ symbol_pin: pin, logical_pin: pin })) }],
  }
  if (part) {
    const terminalPorts = new Map(sourcePins.map(({ port, physicalPin }) => [physicalPin.id, port.id]))
    if (terminalPorts.size !== sourcePins.length) throw new Error(`Ambiguous terminal mapping: ${entry.type}`)
    const terminals = part.package.pins.map(pin => ({
      id: identifier(pin.id, 'terminal'),
      ...(terminalPorts.has(pin.id) ? { logical_pin: terminalPorts.get(pin.id) } : {}),
    }))
    footprints.push({ id: component, pads: part.package.pins.map(pin => ({
      id: pin.id, at_nm: [mmToNm(pin.positionMm.x), mmToNm(pin.positionMm.z)],
    })) })
    variant.package = {
      footprint: component, terminals, pads: terminals.map(({ id }) => ({ pad: id, terminal: id })),
    }
    const packageId = identifier(`${component}.${part.package.id}`, 'variant package ID')
    const packageRevision = revision(part.package.revision)
    packages.push({ id: packageId, revision: packageRevision, component, component_revision: componentRevision,
      variant: variantId, extensions: { 'cirnet.catalog-package': part.package } })
    const profile = profiles.get(JSON.stringify([part.package.id, part.package.revision]))
    if (profile) {
      mechanics.push({
        id: identifier(`${component}.${profile.id}`, 'variant mechanical profile'), revision: revision(profile.revision),
        component, component_revision: componentRevision, variant: variantId,
        package: packageId, package_revision: packageRevision, geometry_revision: revision(profile.revision),
        exits: profile.pins.map(pin => ({
          terminal: pin.pinId, position_mm: [pin.bodyExitMm.x, pin.bodyExitMm.y, pin.bodyExitMm.z],
        })),
        min_length_mm: profile.minLeadLengthMm, max_length_mm: profile.maxLeadLengthMm,
        bend_radius_mm: profile.minBendRadiusMm, body_clearance_mm: profile.bodyClearanceMm,
        max_controls: profile.maxControlsPerLead, contact_stub_mm: profile.contactStubMm,
        exit_straight_mm: profile.exitStraightMm, body_lift_mm: profile.maxBodyLiftMm,
        extensions: { 'cirnet.catalog-mechanics': profile },
      })
    }
  }
  components.push({
    id: component, revision: componentRevision, name: part?.name ?? entry.type, pins, variants: [variant],
    extensions: { 'cirnet.catalog-type': { type: entry.type, execution: entry.execution } },
  })
  if (entry.ports.length) ports.push({
    component, revision: componentRevision,
    ports: entry.ports.map(port => ({
      pin: port.id, direction: port.direction, width: port.width ?? 1, domain: port.domain.toLowerCase(),
    })),
  })
  const switches = new Set((part?.internalConnections ?? []).flatMap(connection =>
    typeof connection.when?.equals === 'boolean' ? [connection.when.property] : []))
  if (['DC_SUPPLY', 'DIGITAL_SWITCH', 'DIGITAL_INPUT', 'INPUT'].includes(entry.type)) switches.add('state')
  if (switches.size) controls.push({ component, revision: componentRevision,
    controls: [...switches].map(id => ({ id: identifier(id, 'control'), width: 1 })) })
  if (pinIds.length && (['DIGITAL', 'DC_DIGITAL'].includes(entry.execution) || part && entry.execution === 'UNAVAILABLE')) {
    bindings.push({
      component: { component_id: component, revision: componentRevision, variant: variantId },
      // Use the axial model's authored resistance parameter without changing the catalog part.
      model: entry.type === 'GENERIC_RESISTOR' && component === 'GENERIC-RESISTOR-AXIAL' ? 'RESISTOR_AXIAL' : entry.type,
      ports: Object.fromEntries(pinIds.map(pin => [pin, pin])),
    })
  }
}

const boards = boardCatalog.profiles.map(board => {
  const nodes = new Map()
  const contactIds = new Map()
  const contacts = board.contacts.map(row => {
    const id = boardIdentifier(row.contactId)
    if (contactIds.has(id)) throw new Error(`Duplicate contact: ${board.id}/${id}`)
    contactIds.set(id, row.contactId)
    if (row.nodeId) {
      const node = boardIdentifier(row.nodeId)
      if (!nodes.has(node)) nodes.set(node, [])
      nodes.get(node).push(id)
    }
    const mmPerUnit = 2.54 / board.pitch
    return { id, position_mm: row.localPosition.map(value => value * mmPerUnit) }
  })
  return {
    id: identifier(board.id, 'board ID'), revision: revision(board.version), contacts,
    nodes: [...nodes].map(([id, contacts]) => ({ id, contacts })),
    extensions: { 'cirnet.catalog-board': { types: board.moduleTypes, contact_ids: Object.fromEntries(contactIds) } },
  }
})

const library = {
  format: 'cirnet.document', format_version: '1.0', id: libraryId, kind: 'library',
  schema_version: 'cirnet-library-1.1', extensions: {},
  payload: {
    library: { namespace: libraryId, version, name: 'CIRNET Standard', symbols, footprints, components },
    ports, boards, packages, mechanics, controls,
  },
}
const libraryBytes = JSON.stringify(library) + '\n'
const digest = createHash('sha256').update(libraryBytes).digest('hex')
for (const binding of bindings) binding.component.library = { id: libraryId, version, sha256: digest }
await mkdir(output, { recursive: true })
await writeFile(join(output, `${libraryId}.cirlib`), libraryBytes, { flag: 'wx' })
await writeFile(join(output, `${libraryId}-bindings.json`), JSON.stringify({ version: 1, bindings }) + '\n', { flag: 'wx' })
console.log(JSON.stringify({ components: components.length, boards: boards.length, bindings: bindings.length, sha256: digest }))
