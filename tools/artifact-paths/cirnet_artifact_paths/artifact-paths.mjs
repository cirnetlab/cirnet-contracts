// Compatibility entrypoint for sibling build scripts.
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { runArtifactCli } from '../../../packages/artifact-paths/cirnet_artifact_paths/artifact-paths.mjs'
export * from '../../../packages/artifact-paths/cirnet_artifact_paths/artifact-paths.mjs'

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) runArtifactCli()
