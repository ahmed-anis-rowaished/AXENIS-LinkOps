$ErrorActionPreference = 'Stop'
$repository = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $repository
try {
  $steps = @(
    @('pnpm', 'install', '--frozen-lockfile'),
    @('pnpm', 'typecheck'),
    @('pnpm', 'lint'),
    @('pnpm', 'format:check'),
    @('pnpm', 'test:web'),
    @('pnpm', 'build:web'),
    @('cargo', 'fmt', '--all', '--', '--check'),
    @('cargo', 'check', '--workspace'),
    @('cargo', 'test', '--workspace'),
    @('cargo', 'clippy', '--workspace', '--all-targets', '--', '-D', 'warnings')
  )
  foreach ($step in $steps) {
    $tool = $step[0]
    $arguments = $step[1..($step.Length - 1)]
    Write-Output "Running $tool $($arguments -join ' ')"
    & $tool @arguments
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
  }
} finally {
  Pop-Location
}
