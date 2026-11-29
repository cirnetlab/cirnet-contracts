# Compatibility entrypoint for existing parity workflows.
[CmdletBinding()]
param([string]$Wheelhouse)

& (Join-Path $PSScriptRoot '../tools/verification/test-native-parity.ps1') @PSBoundParameters
