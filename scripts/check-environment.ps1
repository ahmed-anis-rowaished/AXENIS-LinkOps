$ErrorActionPreference = 'Stop'

function Show-Tool([string]$Name, [string[]]$Arguments) {
  $tool = Get-Command $Name -ErrorAction SilentlyContinue
  if (-not $tool) {
    Write-Output "$Name : MISSING"
    return
  }
  $version = & $tool.Source @Arguments 2>&1 | Select-Object -First 1
  Write-Output "$Name : $version"
}

Show-Tool 'git' @('--version')
Show-Tool 'node' @('--version')
Show-Tool 'pnpm' @('--version')
Show-Tool 'rustup' @('--version')
Show-Tool 'rustc' @('--version')
Show-Tool 'cargo' @('--version')

$vswhere = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path -LiteralPath $vswhere) {
  $install = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
  if ($install) { Write-Output "MSVC : $install" } else { Write-Output 'MSVC : MISSING' }
} else {
  Write-Output 'MSVC : UNVERIFIED'
}

$drive = (Get-Item -LiteralPath $PSScriptRoot).PSDrive
Write-Output "Workspace free space (GB): $([math]::Round($drive.Free / 1GB, 1))"
