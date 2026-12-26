param([string]$Makudon=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\makudon')))
$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
Set-Location $repo
$android=Get-Content -LiteralPath (Join-Path $Makudon '.local\android.json') -Raw | ConvertFrom-Json
$classes=Join-Path $Makudon 'app\build\intermediates\built_in_kotlinc\release\compileReleaseKotlin\classes'
if(-not(Test-Path -LiteralPath (Join-Path $classes 'io\github\xrisium\makudon\data\LibraryArchive.class'))){throw 'Requires existing local Makudon release JVM classes; this script never builds or changes Makudon.'}
$stdlib=Get-ChildItem -LiteralPath (Join-Path $env:USERPROFILE '.gradle\caches\modules-2\files-2.1\org.jetbrains.kotlin\kotlin-stdlib\2.2.10') -Recurse -Filter '*.jar' | Select-Object -First 1 -ExpandProperty FullName
$root=Join-Path $repo ('.local\interop-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$cargo=Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
& $cargo run --locked --offline --example interop -- prepare $root
if($LASTEXITCODE){throw 'Shuttle fixture creation failed'}
$commonmark=Get-ChildItem -LiteralPath (Join-Path $env:USERPROFILE '.gradle\caches\modules-2\files-2.1\org.commonmark') -Recurse -Filter '*.jar' | Select-Object -ExpandProperty FullName
$classpath=(@($classes,$stdlib)+@($commonmark)) -join ';'
& (Join-Path $android.jdk 'bin\javac.exe') -encoding UTF-8 -cp $classpath -d $root scripts\MakudonInterop.java
if($LASTEXITCODE){throw 'Java harness compilation failed'}
& (Join-Path $android.jdk 'bin\java.exe') -cp ($root+';'+$classpath) MakudonInterop $root
if($LASTEXITCODE){throw 'Makudon interoperability failed'}
& $cargo run --locked --offline --example interop -- verify $root
if($LASTEXITCODE){throw 'Shuttle verification failed'}
Write-Output "Fixtures: $root"
