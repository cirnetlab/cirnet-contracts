// Graph invariants that require reference resolution after JSON Schema validation.
function circuitGraphIssue(graph) {
  function require(condition, instancePath, message) {
    if (!condition) throw { instancePath, keyword: 'circuitGraphInvariant', params: {}, message }
  }
  function unique(items, path) {
    const set = new Set(items)
    require(set.size === items.length, path, 'duplicate identity')
    return set
  }
  function hierarchy(rows, path) {
    const parents = new Map(rows.map(row => [row.id, row.parent]))
    const done = new Set()
    for (const id of parents.keys()) {
      const active = new Set()
      let key = id
      while (key !== undefined && !done.has(key)) {
        require(!active.has(key), path, 'parent cycle')
        require(parents.has(key), path, 'missing parent')
        active.add(key)
        key = parents.get(key)
      }
      for (const row of active) done.add(row)
    }
  }
  function opaque(text, path) {
    if (text === undefined) return
    let value
    try { value = JSON.parse(text) } catch { require(false, path, 'invalid encoded JSON') }
    require(value !== null && typeof value === 'object' && !Array.isArray(value), path, 'expected an encoded JSON object')
  }
  function nanometres(rows, path) {
    require(rows.every(value => {
      const exact = BigInt(value)
      return exact >= -(1n << 63n) && exact < (1n << 63n)
    }), path, 'nanometre coordinate outside i64')
  }
  const pair = (first, second) => JSON.stringify([first, second])
  const terminalKey = terminal => pair(terminal.instance, terminal.port)
  const ids = rows => rows.map(row => row.id)
  try {
    const sheets = graph.sheets ?? []
    const sheetIds = unique(ids(sheets), '/sheets')
    hierarchy(sheets, '/sheets')
    const instanceIds = unique(ids(graph.instances), '/instances')
    const ports = new Map()
    for (const instance of graph.instances) {
      ports.set(instance.id, unique(ids(instance.ports), '/instances/ports'))
      opaque(instance.properties_json, '/instances/properties_json')
      const placements = instance.placements ?? []
      unique(ids(placements), '/instances/placements')
      unique(ids(instance.parameters ?? []), '/instances/parameters')
      for (const placement of placements) {
        require(sheetIds.has(placement.sheet), '/instances/placements', 'unknown placement sheet')
        nanometres(placement.position_nm, '/instances/placements/position_nm')
      }
    }
    const terminalExists = terminal => ports.get(terminal.instance)?.has(terminal.port)
    const points = new Map()
    for (const point of graph.connection_points ?? []) {
      require(!points.has(point.id), '/connection_points', 'duplicate point identity')
      require(sheetIds.has(point.sheet), '/connection_points', 'unknown point sheet')
      nanometres(point.position_nm, '/connection_points/position_nm')
      require(point.kind === 'pin' ? point.terminal !== undefined && terminalExists(point.terminal) : point.terminal === undefined,
        '/connection_points/terminal', 'only pin points carry an existing logical terminal')
      points.set(point.id, point)
    }
    const netIds = unique(ids(graph.nets), '/nets')
    const usedPoints = new Set()
    const usedTerminals = new Set()
    for (const net of graph.nets) {
      const terminals = unique(net.terminals.map(terminalKey), '/nets/terminals')
      require(net.terminals.every(terminalExists), '/nets/terminals', 'unknown logical terminal')
      for (const terminal of terminals) {
        require(!usedTerminals.has(terminal), '/nets/terminals', 'logical terminal belongs to multiple nets')
        usedTerminals.add(terminal)
      }
      for (const id of net.points ?? []) {
        const point = points.get(id)
        require(point !== undefined, '/nets/points', 'unknown point')
        require(!usedPoints.has(id), '/nets/points', 'point belongs to multiple nets')
        require(point.terminal === undefined || terminals.has(terminalKey(point.terminal)), '/nets/points', 'point terminal is outside the net')
        usedPoints.add(id)
      }
      for (const edge of net.directed_edges ?? []) {
        require(terminals.has(terminalKey(edge.source)) && terminals.has(terminalKey(edge.destination)), '/nets/directed_edges', 'edge endpoints are outside the net')
        opaque(edge.metadata_json, '/nets/directed_edges/metadata_json')
      }
    }
    const buses = graph.buses ?? []
    unique(ids(buses), '/buses')
    for (const bus of buses) {
      unique(bus.members.map(row => row.index), '/buses/members')
      require(bus.members.every(row => netIds.has(row.net)), '/buses/members', 'unknown bus net')
    }
    for (const type of ['inputs', 'controls']) {
      const rows = graph[type] ?? []
      const path = '/' + type
      unique(rows.map(row => pair(row.instance, row.id)), path)
      require(rows.every(row => instanceIds.has(row.instance)), path, 'unknown setting instance')
      if (type === 'inputs') {
        require(rows.every(row => ports.get(row.instance).has(row.id)), path, 'unknown input port')
      }
    }
    const memory = graph.memory ?? []
    unique(memory.map(row => pair(row.instance, row.slot)), '/memory')
    for (const row of memory) {
      require(instanceIds.has(row.instance), '/memory', 'unknown memory instance')
      if (row.words !== undefined) {
        require(row.words.length === row.depth, '/memory/words', 'word count differs from depth')
        const limit = 1n << BigInt(row.word_bits)
        require(row.words.every(word => BigInt('0x' + word) < limit), '/memory/words', 'word exceeds the declared width')
      }
    }
    const physical = graph.physical
    if (physical !== undefined) {
      unique(ids(physical.instances), '/physical/instances')
      hierarchy(physical.instances, '/physical/instances')
      const placements = new Map(physical.instances.map(row => [row.id, row]))
      for (const row of physical.instances) {
        const norm = row.rotation_xyzw.reduce((sum, item) => sum + item * item, 0)
        require(Math.abs(norm - 1) <= 1e-9, '/physical/instances/rotation_xyzw', 'rotation must be a unit quaternion')
        require(row.schematic_instance === undefined || instanceIds.has(row.schematic_instance), '/physical/instances', 'unknown schematic instance')
        if (row.terminal_ports !== undefined) {
          const path = '/physical/instances/terminal_ports'
          const known = ports.get(row.schematic_instance)
          unique(row.terminal_ports.map(binding => binding.terminal), path)
          require(known && row.terminal_ports.every(binding => known.has(binding.port)), path, 'physical terminal references an unknown schematic port')
        }
        if (row.package !== undefined) {
          const fields = [row.package.profile, row.package.profile_revision, row.package.geometry_revision]
          require(fields.every(value => value !== undefined) || fields.every(value => value === undefined),
            '/physical/instances/package', 'incomplete mechanical profile revision')
        }
      }
      unique(physical.boards.map(row => row.instance), '/physical/boards')
      const boards = new Map()
      for (const row of physical.boards) {
        require(placements.has(row.instance), '/physical/boards', 'unknown board instance')
        boards.set(row.instance, unique(ids(row.contacts), '/physical/boards/contacts'))
      }
      unique(physical.mounts.map(row => row.instance), '/physical/mounts')
      for (const row of physical.mounts) {
        const contacts = boards.get(row.board)
        require(contacts !== undefined, '/physical/mounts', 'unknown mount board')
        require(placements.get(row.instance)?.parent === row.board, '/physical/mounts', 'mounted part must be relative to its board')
        const terminals = unique(row.contacts.map(binding => binding.terminal), '/physical/mounts/contacts')
        require(row.contacts.every(binding => contacts.has(binding.contact)), '/physical/mounts/contacts', 'unknown contact on mount board')
        require(row.mode === 'flexible' || (row.leads === undefined && row.routing_template === undefined), '/physical/mounts', 'lead controls require flexible mode')
        const leads = unique((row.leads ?? []).map(lead => lead.terminal), '/physical/mounts/leads')
        require([...leads].every(lead => terminals.has(lead)), '/physical/mounts/leads', 'lead terminal has no contact binding')
      }
      const jumpers = physical.jumpers ?? []
      unique(ids(jumpers), '/physical/jumpers')
      for (const row of jumpers) {
        require([row.start, row.end].every(endpoint => boards.get(endpoint.board)?.has(endpoint.contact)), '/physical/jumpers', 'unknown jumper endpoint')
        opaque(row.properties_json, '/physical/jumpers/properties_json')
      }
      const links = physical.links ?? []
      unique([...ids(jumpers), ...ids(links)], '/physical/links')
      const validEndpoint = endpoint => endpoint.kind === 'contact'
        ? boards.get(endpoint.board)?.has(endpoint.contact)
        : ports.get(placements.get(endpoint.instance)?.schematic_instance)?.has(endpoint.port)
      const endpointKey = endpoint => endpoint.kind === 'contact'
        ? JSON.stringify(['contact', endpoint.board, endpoint.contact])
        : JSON.stringify(['port', endpoint.instance, endpoint.port])
      const pairs = new Set()
      for (const row of links) {
        require(validEndpoint(row.start) && validEndpoint(row.end), '/physical/links', 'unknown assembly port or board contact')
        const start = endpointKey(row.start), end = endpointKey(row.end)
        require(start !== end && (row.start.kind === 'port' || row.end.kind === 'port'),
          '/physical/links', 'a physical link needs distinct endpoints and an assembly port')
        const pair = JSON.stringify([start, end].sort())
        require(!pairs.has(pair), '/physical/links', 'duplicate physical link')
        pairs.add(pair)
        opaque(row.properties_json, '/physical/links/properties_json')
      }
    }
    if (graph.provenance.kind === 'native') {
      const resources = graph.provenance.resources
      unique(ids(resources), '/provenance/resources')
      const revisions = new Map(resources.map(row => [row.id, row]))
      require(revisions.get(graph.provenance.schematic_id)?.kind === 'schematic',
        '/provenance/schematic_id', 'missing schematic source revision')
      require(graph.provenance.assembly_id === undefined || revisions.get(graph.provenance.assembly_id)?.kind === 'assembly',
        '/provenance/assembly_id', 'missing assembly source revision')
      const check = pin => {
        if (pin !== undefined) {
          require(revisions.get(pin.id)?.sha256 === pin.sha256, '/provenance/resources', 'missing exact resource revision')
        }
      }
      for (const row of graph.instances) {
        require(row.component.library !== undefined, '/instances/component', 'native component requires a library revision')
        check(row.component.library)
      }
      for (const row of memory) check(row.asset)
      for (const row of physical?.instances ?? []) {
        check(row.model)
        check(row.package?.geometry)
        check(row.package?.profile_geometry)
        if (row.component !== undefined) {
          require(row.component.library !== undefined, '/physical/instances/component', 'native component requires a library revision')
          check(row.component.library)
        }
      }
      for (const row of physical?.boards ?? []) {
        check(row.library)
        check(row.model)
        check(row.insertion)
      }
    }
    opaque(graph.presentation_json, '/presentation_json')
    opaque(graph.extensions_json, '/extensions_json')
    return null
  } catch (issue) {
    if (issue?.keyword === 'circuitGraphInvariant') return issue
    throw issue
  }
}

export function CircuitGraphV13(value) {
  if (!CircuitGraphV13Shape(value)) {
    CircuitGraphV13.errors = CircuitGraphV13Shape.errors
    return false
  }
  const issue = circuitGraphIssue(value)
  CircuitGraphV13.errors = issue === null ? null : [issue]
  return issue === null
}
