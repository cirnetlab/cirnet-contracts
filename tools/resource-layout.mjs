import { lstat, readFile, realpath, writeFile } from 'node:fs/promises'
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

export async function checkResourceAliases(root, aliases, sync = false) {
  root = await realpath(root)
  async function inside(path) {
    const fromRoot = relative(root, await realpath(path))
    if (isAbsolute(fromRoot) || fromRoot === '..' || fromRoot.startsWith('..' + sep)) {
      throw Error('Resource escapes its source root: ' + path)
    }
  }
  for (const [alias, source] of aliases) {
    const input = resolve(root, source)
    const target = resolve(root, alias)
    await inside(input)
    await inside(dirname(target))
    const existing = await lstat(target).catch(error => {
      if (error.code === 'ENOENT' && sync) return null
      throw error
    })
    if (existing && !existing.isFile()) throw Error('Expected a regular resource alias: ' + alias)
    const content = await readFile(input)
    if (sync) await writeFile(target, content)
    else if (!(await readFile(target)).equals(content)) {
      throw Error('Generated resource alias differs from ' + source + ': ' + alias)
    }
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
  const option = process.argv[2]
  if (process.argv.length !== 3 || !['--check', '--sync'].includes(option)) {
    throw Error('Usage: node tools/resource-layout.mjs --check|--sync')
  }
  const root = fileURLToPath(new URL('../', import.meta.url))
  const aliases = await readResourceAliases(root)
  await checkResourceAliases(root, aliases, option === '--sync')
  console.log('Verified resource aliases: ' + aliases.size)
}
