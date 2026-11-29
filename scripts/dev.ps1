param([ValidateSet('Check','Test','Build','Release','Run')][string]$Action = 'Check')
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path $PSScriptRoot -Parent
Set-Location $repoRoot
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$cargoExe = Join-Path $cargoHome 'bin\cargo.exe'
if (-not (Test-Path $cargoExe)) { throw 'Rust is not installed; see docs/development.md.' }
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vsRoot = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vsRoot) { throw 'Visual C++ x64 Build Tools not found.' }
$devCmd = Join-Path $vsRoot 'Common7\Tools\VsDevCmd.bat'
$devEnv = & $env:ComSpec /s /c "`"$devCmd`" -no_logo -arch=x64 -host_arch=x64 >nul && set"
foreach ($line in $devEnv) {
    if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], 'Process') }
}
$env:PATH = (Join-Path $cargoHome 'bin') + ';' + $env:PATH
function Invoke-Cargo([string[]]$CargoArgs) {
    & $cargoExe @CargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo $($CargoArgs -join ' ') failed ($LASTEXITCODE)." }
}
switch ($Action) {
    'Check' {
        Invoke-Cargo -CargoArgs @('fmt','--all','--','--check')
        Invoke-Cargo -CargoArgs @('clippy','--locked','--all-targets','--','-D','warnings')
        Invoke-Cargo -CargoArgs @('test','--locked')
    }
    'Test' { Invoke-Cargo -CargoArgs @('test','--locked') }
    'Build' { Invoke-Cargo -CargoArgs @('build','--locked') }
    'Release' {
        Invoke-Cargo -CargoArgs @('build','--locked','--release')
        New-Item -ItemType Directory -Path dist -Force | Out-Null
        $output = Join-Path $repoRoot 'dist\MakudonShuttle-0.1.0-preview-windows-x64.exe'
        Copy-Item -LiteralPath target\x86_64-pc-windows-msvc\release\makudon-shuttle.exe -Destination $output -Force
        $hash = (Get-FileHash -LiteralPath $output -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $([IO.Path]::GetFileName($output))" | Set-Content -LiteralPath "$output.sha256" -Encoding ascii
        Get-Item -LiteralPath $output | Select-Object FullName,Length
    }
    'Run' { Invoke-Cargo -CargoArgs @('run','--locked') }
}
