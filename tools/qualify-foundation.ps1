[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $Sources,
    [switch] $RunPortableSmoke
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$control = Split-Path -Parent $PSScriptRoot
$consumerPath = 'tests/foundation_consumer'
$selection = Get-Content -Raw (Join-Path $control "$consumerPath/selection.json") |
    ConvertFrom-Json -AsHashtable
if ($selection.state -cnotin @('candidate', 'qualified')) {
    throw 'Select a Foundation state of candidate or qualified'
}
$sourceRoot = (Resolve-Path -LiteralPath $Sources).Path
$repos = @{
    'cirnet-format-project' = Join-Path $sourceRoot 'cirnet-format-project'
    'cirnet-project-manager' = Join-Path $sourceRoot 'cirnet-project-manager'
    'cirnet-contracts' = Join-Path $sourceRoot 'cirnet-contracts'
}
$format = $repos['cirnet-format-project']
$manager = $repos['cirnet-project-manager']
$contracts = $repos['cirnet-contracts']
$consumer = Join-Path $contracts $consumerPath
$adapter = Join-Path $contracts 'packages/format-projection'
$rust = $selection.rust

function Get-Digest([string] $Path) {
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Assert-Digest([string] $Path, [string] $Expected) {
    if ($Expected -cnotmatch '^[a-f0-9]{64}$' -or (Get-Digest $Path) -cne $Expected) {
        throw "SHA-256 mismatch for $Path"
    }
}

function Assert-SourceSelection {
    foreach ($name in ($repos.Keys | Sort-Object)) {
        $root = $repos[$name]
        $spec = $selection.repositories[$name]
        if ($spec.revision -cnotmatch '^[a-f0-9]{40}$' -or $spec.gitTree -cnotmatch '^[a-f0-9]{40}$') {
            throw "Supply the approved closure commit and Git tree for $name before qualification"
        }
        if ((git -C $root rev-parse HEAD) -cne $spec.revision -or
            (git -C $root rev-parse 'HEAD^{tree}') -cne $spec.gitTree) {
            throw "Selected revision or Git tree does not match $name"
        }
        if (git -C $root status --porcelain --untracked-files=normal) {
            throw "Source checkout is not clean in $name"
        }
        $manifest = Get-Content -Raw (Join-Path $root 'Cargo.toml')
        if ($manifest -cnotmatch ('(?m)^version = "' + [regex]::Escape($spec.release) + '"\r?$') -or
            $manifest -cnotmatch ('(?m)^rust-version = "' + [regex]::Escape(($spec.msrv -replace '\.0$', '')) + '"\r?$')) {
            throw "Version or MSRV does not match $name"
        }
        $locks = @('Cargo.lock')
        if ($name -eq 'cirnet-contracts') {
            $locks += @('packages/format-projection/Cargo.lock', 'packages/public-sdk/package-lock.json')
        }
        foreach ($file in $locks) {
            Assert-Digest (Join-Path $root $file) $spec.locks[$file]
        }
    }
    $adapterManifest = Get-Content -Raw (Join-Path $adapter 'Cargo.toml')
    $adapterRelease = [regex]::Escape($selection.adapter.release)
    $adapterMsrv = [regex]::Escape(($selection.adapter.msrv -replace '\.0$', ''))
    if ($adapterManifest -cnotmatch ('(?m)^version = "' + $adapterRelease + '"\r?$') -or
        $adapterManifest -cnotmatch ('(?m)^rust-version = "' + $adapterMsrv + '"\r?$')) {
        throw 'Format Projection version or MSRV does not match the selection'
    }
    Assert-Digest (Join-Path $contracts 'contracts/fingerprints.json') $selection.contractsFingerprintsSha256
}

function Invoke-Cargo([string] $Root, [string] $Toolchain, [string[]] $Arguments) {
    Push-Location -LiteralPath $Root
    try { & cargo "+$Toolchain" @Arguments }
    finally { Pop-Location }
}

function Read-DependencySelection([string] $Root, [string] $FormatProfile) {
    $metadata = Invoke-Cargo $Root $rust @('metadata', '--format-version=1', '--locked')
    $graph = ($metadata -join [Environment]::NewLine) | ConvertFrom-Json -AsHashtable
    $resolved = @($graph.packages | Where-Object name -CEQ 'cirnet-format-project')
    $revision = $selection.repositories['cirnet-format-project'].revision
    $expected = "git+https://github.com/cirnetlab/cirnet-format-project.git?rev=$revision#$revision"
    $nodes = @{}
    foreach ($node in $graph.resolve.nodes) { $nodes[$node.id] = $node }
    if ($FormatProfile) {
        if ($resolved.Count -ne 1 -or $resolved[0].source -cne $expected) {
            throw "Unexpected Format Core dependency selection in $Root"
        }
        $actual = @($nodes[$resolved[0].id].features | Sort-Object -CaseSensitive)
        $selected = @($selection.formatDependencyFeatures[$FormatProfile] | Sort-Object -CaseSensitive)
        if (($actual -join ',') -cne ($selected -join ',')) {
            throw "Unexpected Format Core features in $Root"
        }
    } elseif ($Root -eq $contracts -and $resolved.Count -ne 0) {
        throw 'Independent Contracts Core acquired a Format Core dependency'
    }
    if ($Root -in @($contracts, $adapter) -and
        ($graph.packages | Where-Object name -CEQ 'cirnet-project-manager')) {
        throw 'Contracts or Format Projection acquired a Project Manager dependency'
    }
    $graph.packages | ForEach-Object {
        $node = $nodes[$_.id]
        [ordered]@{
            name = $_.name
            version = $_.version
            source = $_.source
            features = @($node.features | Sort-Object -CaseSensitive)
        }
    } | Sort-Object -Property name,version,source
}

if ((node --version) -cne "v$($selection.node)") {
    throw 'Node version does not match the foundation selection'
}
Assert-SourceSelection
$controlLock = Join-Path $control "$consumerPath/Cargo.lock"
$selectedLock = Join-Path $consumer 'Cargo.lock'
Assert-Digest $controlLock $selection.consumerLockSha256
if ($selection.bootstrapHistoricalConsumerLock -ne $false) {
    throw 'Closure qualification requires the selected Contracts commit to include its consumer lock'
}
$consumerLockEntry = git -C $contracts ls-tree HEAD -- "$consumerPath/Cargo.lock"
if (!$consumerLockEntry -or $consumerLockEntry -cnotmatch '^100(644|755) blob [a-f0-9]{40}\t') {
    throw 'The selected Contracts Git tree must track the consumer lock as a regular file'
}
Assert-Digest $selectedLock $selection.consumerLockSha256

$allocator = Join-Path $contracts 'packages/artifact-paths/artifact-paths.mjs'
$roots = @($repos.Values | Sort-Object) + $control
$env:CIRNET_ARTIFACTS_CONTEXT = @{ owner = 'cirnet-contracts'; roots = $roots } | ConvertTo-Json -Compress
$env:CIRNET_ARTIFACTS_SESSION = node $allocator
if (!$env:CIRNET_ARTIFACTS_SESSION) { throw 'Missing external artifact session' }
$session = $env:CIRNET_ARTIFACTS_SESSION
$evidence = New-Item -ItemType Directory -Path (Join-Path $session 'evidence')
if ($env:GITHUB_ENV) { "CIRNET_FOUNDATION_EVIDENCE=$($evidence.FullName)" >> $env:GITHUB_ENV }
Copy-Item -LiteralPath (Join-Path $control "$consumerPath/selection.json") -Destination $evidence.FullName
$env:CARGO_TARGET_DIR = Join-Path $session 'target'
$env:RUSTUP_TOOLCHAIN = $rust
$env:RUSTDOCFLAGS = '-D warnings'
$env:TMP = $env:TEMP = $env:TMPDIR = $session
$env:npm_config_cache = Join-Path $session 'npm-cache'
$env:CIRNET_ARTIFACT_PATHS_MODULE = [uri]::new($allocator).AbsoluteUri
$env:CIRNET_SDK_NODE_TOOLS = Join-Path $session 'sdk-tools'
$env:CIRNET_SDK_TEST_OUTPUT = Join-Path $session 'sdk-tests'
$env:CIRNET_INTEGRATED_GRAPH = Join-Path $evidence.FullName 'exchange.json'

$inventories = [ordered]@{}
foreach ($name in ($repos.Keys | Sort-Object)) {
    $root = $repos[$name]
    $file = Join-Path $evidence.FullName "$name-source.json"
    $rows = @(git -C $root ls-files | Sort-Object -CaseSensitive | ForEach-Object {
        [ordered]@{ path = $_; sha256 = Get-Digest (Join-Path $root $_) }
    })
    $rows | ConvertTo-Json -Depth 4 -Compress | Set-Content -LiteralPath $file -NoNewline
    $inventories[$name] = Get-Digest $file
}
$inventories | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $evidence.FullName 'source-inventory-sha256.json')

rustup toolchain install $rust --profile minimal --component rustfmt --component clippy
$toolVersions = & rustc "+$rust" -vV
$toolVersions | Set-Content -LiteralPath (Join-Path $evidence.FullName 'rustc.txt')
$hostTarget = ($toolVersions | Where-Object { $_.StartsWith('host: ') }).Substring(6)
$version = $selection.repositories['cirnet-contracts'].release
$requiredArtifacts = @(
    'exchange.json',
    'hardware-v2.pb',
    "cirnet-contracts-native-$version.crate",
    "cirnet-contracts-$version.tgz"
)
if ($IsWindows) {
    $requiredArtifacts += @('native/bin/cirnet-contracts.exe', 'native/contracts-native-manifest.json')
} else {
    $requiredArtifacts += 'native/cirnet-contracts'
}
if ($RunPortableSmoke) { $requiredArtifacts += 'foundation-portable.wasm' }
$expectedArtifacts = $selection.expectedArtifactSha256[$hostTarget]
if ($selection.state -eq 'qualified') {
    foreach ($path in $requiredArtifacts) {
        if (!$expectedArtifacts -or $expectedArtifacts[$path] -cnotmatch '^[a-f0-9]{64}$') {
            throw "Missing expected artifact SHA-256 for $hostTarget $path"
        }
    }
}

$deps = [ordered]@{
    format = @(Read-DependencySelection $format '')
    manager = @(Read-DependencySelection $manager 'manager')
    contracts = @(Read-DependencySelection $contracts '')
    adapter = @(Read-DependencySelection $adapter 'adapter')
    consumer = @(Read-DependencySelection $consumer 'consumer')
}
$deps | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath (Join-Path $evidence.FullName 'dependencies.json')
foreach ($root in @($format, $manager, $contracts, $adapter, $consumer)) {
    Invoke-Cargo $root $rust @('fmt', '--all', '--check')
    Invoke-Cargo $root $rust @('clippy', '--locked', '--all-targets', '--', '-D', 'warnings')
    Invoke-Cargo $root $rust @('build', '--locked')
    Invoke-Cargo $root $rust @('test', '--locked')
    Invoke-Cargo $root $rust @('doc', '--locked', '--no-deps')
}
Invoke-Cargo $format $rust @('test', '--locked', '--no-default-features', '--features', 'package')
Invoke-Cargo $format $rust @('test', '--locked', '--no-default-features')
Invoke-Cargo $manager $rust @('test', '--locked', '--no-default-features')
if ($IsWindows) {
    Invoke-Cargo $format $rust @('test', '--locked', '--test', 'native', 'symlinked_native_resources_are_rejected', '--', '--ignored')
}

if ($RunPortableSmoke) {
    foreach ($name in ($repos.Keys | Sort-Object)) {
        $msrv = $selection.repositories[$name].msrv
        rustup toolchain install $msrv --profile minimal
        Invoke-Cargo $repos[$name] $msrv @('check', '--locked', '--all-targets')
    }
    rustup toolchain install $selection.adapter.msrv --profile minimal
    Invoke-Cargo $adapter $selection.adapter.msrv @('check', '--locked', '--all-targets')
    rustup target add wasm32-unknown-unknown --toolchain $rust
    Invoke-Cargo $format $rust @('build', '--locked', '--lib', '--no-default-features', '--target', 'wasm32-unknown-unknown')
    Invoke-Cargo $format $rust @('build', '--locked', '--lib', '--no-default-features', '--features', 'package', '--target', 'wasm32-unknown-unknown')
    Invoke-Cargo $manager $rust @('build', '--locked', '--lib', '--no-default-features', '--target', 'wasm32-unknown-unknown')
    $portable = Join-Path $env:CARGO_TARGET_DIR 'wasm32-unknown-unknown/debug'
    $module = Join-Path $evidence.FullName 'foundation-portable.wasm'
    $rustcArgs = @(
        "+$rust", '--edition', '2024', '--crate-type', 'cdylib', '--target', 'wasm32-unknown-unknown',
        '-L', "dependency=$(Join-Path $portable 'deps')",
        '-L', "dependency=$(Join-Path $env:CARGO_TARGET_DIR 'debug/deps')",
        '--extern', "cirnet_project_manager=$(Join-Path $portable 'libcirnet_project_manager.rlib')",
        '-o', $module, (Join-Path $control "$consumerPath/portable.rs")
    )
    & rustc @rustcArgs
    node --input-type=module -e 'import fs from "node:fs"; const {instance} = await WebAssembly.instantiate(fs.readFileSync(process.argv[1])); if(instance.exports.validate_and_project() !== 42) throw Error("Foundation WASM smoke failed");' $module
}

Push-Location -LiteralPath $contracts
try {
    node tools/resource-layout.mjs --check
    New-Item -ItemType Directory -Path $env:CIRNET_SDK_NODE_TOOLS, $env:CIRNET_SDK_TEST_OUTPUT | Out-Null
    Copy-Item -LiteralPath 'packages/public-sdk/package.json', 'packages/public-sdk/package-lock.json' -Destination $env:CIRNET_SDK_NODE_TOOLS
    $sdkLock = Join-Path $env:CIRNET_SDK_NODE_TOOLS 'package-lock.json'
    $sdkLockDigest = $selection.repositories['cirnet-contracts'].locks['packages/public-sdk/package-lock.json']
    $npm = if ($IsWindows) { 'npm.cmd' } else { 'npm' }
    Assert-Digest $sdkLock $sdkLockDigest
    & $npm --prefix $env:CIRNET_SDK_NODE_TOOLS ci --no-audit --no-fund
    Assert-Digest $sdkLock $sdkLockDigest
    & $npm --prefix $env:CIRNET_SDK_NODE_TOOLS ls --all --json |
        Set-Content -LiteralPath (Join-Path $evidence.FullName 'npm-dependencies.json')
    node (Join-Path $format 'tests/check-schemas.cjs') (Join-Path $env:CIRNET_SDK_NODE_TOOLS 'node_modules/ajv/dist/2020.js')
    Invoke-Cargo $contracts $rust @('test', '--locked', '--test', 'generator_parity', '--', '--ignored')

    $native = Join-Path $evidence.FullName 'native'
    if ($IsWindows) {
        ./tools/test-native-parity.ps1
        # MSVC otherwise embeds a wall-clock timestamp and a changing CodeView identifier.
        $previousLinkOptions = $env:_LINK_
        try {
            $env:_LINK_ = "$previousLinkOptions /Brepro".Trim()
            node tools/package-native.mjs $native
        } finally {
            $env:_LINK_ = $previousLinkOptions
        }
        $receipt = Get-Content -Raw (Join-Path $native 'contracts-native-manifest.json') | ConvertFrom-Json
        $crate = Join-Path $env:CARGO_TARGET_DIR "package/$($receipt.crate.filename)"
        node tools/check-native-package.mjs $native $crate
        $cli = Join-Path $native 'bin/cirnet-contracts.exe'
    } else {
        New-Item -ItemType Directory -Path $native | Out-Null
        Invoke-Cargo $contracts $rust @('build', '--locked', '--release', '--no-default-features', '--bin', 'cirnet-contracts')
        Invoke-Cargo $contracts $rust @('package', '--locked', '--no-verify')
        $crate = Join-Path $env:CARGO_TARGET_DIR "package/cirnet-contracts-native-$version.crate"
        $cli = Join-Path $env:CARGO_TARGET_DIR 'release/cirnet-contracts'
        Copy-Item -LiteralPath $cli -Destination $native
        Assert-Digest (Join-Path $native 'cirnet-contracts') (Get-Digest $cli)
    }
    # Preserve binary stdout without allowing PowerShell to re-encode the descriptor.
    $descriptor = Join-Path $evidence.FullName 'hardware-v2.pb'
    node -e 'const {execFileSync}=require("node:child_process"); require("node:fs").writeFileSync(process.argv[2],execFileSync(process.argv[1],["descriptor"]));' $cli $descriptor
    if ($IsWindows) { Assert-Digest $descriptor $receipt.rpcDescriptorSha256 }
    Copy-Item -LiteralPath $crate -Destination $evidence.FullName
    $first = Join-Path $session 'sdk-generation'
    $repeat = Join-Path $session 'sdk-generation-repeat'
    & $cli generate-sdk $contracts $first $env:CIRNET_SDK_NODE_TOOLS
    & $cli generate-sdk $contracts $repeat $env:CIRNET_SDK_NODE_TOOLS
    node "$consumerPath/check_browser.mjs" $env:CIRNET_INTEGRATED_GRAPH (Join-Path $first 'contracts/browser')
    $packed = Join-Path $session 'sdk-pack'
    $packedRepeat = Join-Path $session 'sdk-pack-repeat'
    node tools/check-public-sdk.mjs --source (Join-Path $first 'contracts/browser') --node-tools $env:CIRNET_SDK_NODE_TOOLS --output $packed
    node tools/check-public-sdk.mjs --source (Join-Path $repeat 'contracts/browser') --node-tools $env:CIRNET_SDK_NODE_TOOLS --output $packedRepeat
    $archives = @(Get-ChildItem -LiteralPath $packed -Filter '*.tgz' -File)
    $again = @(Get-ChildItem -LiteralPath $packedRepeat -Filter '*.tgz' -File)
    if ($archives.Count -ne 1 -or $again.Count -ne 1) { throw 'Expected one public SDK archive per generation' }
    Assert-Digest $again[0].FullName (Get-Digest $archives[0].FullName)
    $public = Join-Path $evidence.FullName $archives[0].Name
    Copy-Item -LiteralPath $archives[0].FullName -Destination $public
    Assert-Digest $public (Get-Digest $archives[0].FullName)
    Assert-Digest (Join-Path $evidence.FullName (Split-Path -Leaf $crate)) (Get-Digest $crate)
} finally {
    Pop-Location
}

Assert-SourceSelection
Assert-Digest $selectedLock $selection.consumerLockSha256
$files = [ordered]@{}
Get-ChildItem -LiteralPath $evidence.FullName -File -Recurse | Sort-Object FullName | ForEach-Object {
    $path = [IO.Path]::GetRelativePath($evidence.FullName, $_.FullName).Replace('\', '/')
    $files[$path] = Get-Digest $_.FullName
}
foreach ($path in $requiredArtifacts) {
    if (!$files.Contains($path)) { throw "Missing artifact for $hostTarget $path" }
}
foreach ($path in $expectedArtifacts.Keys) {
    if (!$files.Contains($path) -or $files[$path] -cne $expectedArtifacts[$path]) {
        throw "Artifact SHA-256 mismatch for $hostTarget $path"
    }
}
$files | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $evidence.FullName 'artifact-sha256.json')
