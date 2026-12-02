import { copyFile, lstat, mkdir, readFile, realpath } from 'node:fs/promises'
import { dirname, isAbsolute, relative, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const manifestPath = 'contracts/manifest.json'
const layoutPath = 'tools/resource-aliases.json'

export async function readResourceAliases(root) {
  const pairs = Object.entries(JSON.parse(await readFile(resolve(root, layoutPath), 'utf8')))
  const sources = new Set(pairs.map(([, source]) => source))
  const safe = path => typeof path === 'string' &&
    /^(contracts|device-library|tests\/fixtures)\/(?:[a-zA-Z0-9_-]+\/)*[a-zA-Z0-9_.-]+\.(?:json|proto)$/.test(path)
  if (sources.size !== pairs.length ||
      pairs.some(([alias, source]) => !safe(alias) || !safe(source) || sources.has(alias))) {
    throw Error('Invalid resource alias mapping')
  }
  return new Map(pairs)
}

export async function checkResourceAliases(root, aliases) {
  root = await realpath(root)
  for (const [alias, source] of aliases) {
    const input = resolve(root, source)
    const fromRoot = relative(root, await realpath(input))
    if (isAbsolute(fromRoot) || fromRoot === '..' || fromRoot.startsWith('..' + sep) || !(await lstat(input)).isFile()) {
      throw Error('Expected a regular canonical resource within the source root: ' + source)
    }
    const existing = await lstat(resolve(root, alias)).catch(error => {
      if (error.code !== 'ENOENT') throw error
    })
    if (existing) throw Error('Distribution alias exists in canonical source: ' + alias)
  }
}

export async function projectResourceAliases(root, output, aliases) {
  for (const [alias, source] of aliases) {
    const destination = resolve(output, alias)
    await mkdir(dirname(destination), { recursive: true })
    await copyFile(resolve(root, source), destination)
  }
}

export async function runtimeResource(root, path, aliases) {
  const bytes = await readFile(resolve(root, path))
  if (path !== manifestPath) return bytes
  const published = new Map([...aliases].map(([alias, source]) => [source, alias]))
  const manifest = JSON.parse(bytes)
  for (const entry of manifest.contracts) {
    entry.path = published.get(entry.path) ?? entry.path
  }
  return Buffer.from(JSON.stringify(manifest, null, 2) + '\n')
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (process.argv.length !== 3 || process.argv[2] !== '--check') {
    throw Error('Usage: node tools/resource-layout.mjs --check')
  }
  const root = fileURLToPath(new URL('../', import.meta.url))
  const aliases = await readResourceAliases(root)
  await checkResourceAliases(root, aliases)
  console.log('Verified resource aliases: ' + aliases.size)
}
