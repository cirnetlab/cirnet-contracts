# Compatibility entrypoint for existing parity workflows.
[CmdletBinding()]
param([string]$Wheelhouse)

& (Join-Path $PSScriptRoot '../tools/test-native-parity.ps1') @PSBoundParameters
