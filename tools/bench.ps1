# Only the automatic driving configuration differs from the playable game files.
param([string]$Zeus = "$PSScriptRoot\..\..\zeus2\target\release")
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
if (!(Test-Path game\main.wasm)) { throw "Run build.ps1 before packing test cases." }
New-Item -ItemType Directory -Path target\scenarios -Force | Out-Null
Copy-Item -Path game\* -Destination target\scenarios -Force

# Course, event, players minus one, camera, reduced detail, optional near mode,
# force nearest, far mode, car. A trailing "retro" selects 360p with FXAA.
$examples = [ordered]@{
    coast  = '0 1 0 0 0'
    duel   = '0 1 1 0 0'
    grid   = '3 2 1 0 0'
    dash   = '4 0 0 1 0'
    dashsimple = '4 0 0 1 0 0'
    dashnear = '4 0 0 1 0 1 0 0'
    light  = '3 2 1 0 1'
    night  = '6 0 0 0 0'
    ridge  = '5 2 1 0 0'
    harbor = '1 2 0 0 0'
    canyon = '2 1 0 0 0'
    big    = '3 2 1 0 0 2 1'
    small  = '3 2 1 0 0 1 1'
    flat   = '3 2 1 0 0 0'
    tall   = '0 1 0 0 0 2'
    pine   = '5 2 1 0 0 2'
    pcf    = '3 2 1 0 0 1'
    pcfhi  = '3 2 1 0 0 2'
    pcfsea = '0 1 0 0 0 1'
    sharpsea = '0 1 0 0 0 1 1'
    pcftwo = '0 1 1 0 0 1'
    pcfridge = '5 2 1 0 0 1'
    far256   = '3 2 1 0 0 1 0 1'
    far512   = '3 2 1 0 0 1 0 2'
    farsea   = '0 1 0 0 0 1 0 2'
    faroff   = '3 2 1 0 0 1 0 0'
    singlesea = '0 1 0 0 0 1 0 0'
    dualdash = '3 2 1 1 0'
    darkdash = '6 0 0 1 0'
    splitpass = '4 1 1 1 0'
}
foreach ($case in 'coast','grid','dash','night','dualdash','light') {
    $examples["retro-$case"] = "$($examples[$case]) retro"
}
foreach ($id in 0..7) {
    $examples["cabin$id"] = "0 0 0 1 0 1 0 1 $id"
}
foreach ($item in $examples.GetEnumerator()) {
    Set-Content -Encoding ascii target\scenarios\drive.cfg $item.Value
    & "$Zeus\zeus-cart.exe" pack target/scenarios -o "target/$($item.Key).zcart"
    if ($LASTEXITCODE) { throw "Test pack failed for $($item.Key)" }
}
