param(
    [switch]$Record,
    [switch]$Cook,
    [switch]$Photos,
    [switch]$Release,
    [string]$Zeus = "$PSScriptRoot\..\zeus2\target\release"
)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
function Assert-ToolSuccess {
    if ($LASTEXITCODE -ne 0) { throw "Command failed with exit code $LASTEXITCODE" }
}
New-Item -Force -ItemType Directory target | Out-Null
if ($Cook) {
    $blender = Get-Command blender -ErrorAction SilentlyContinue
    if (!$blender) {
        $blender = Get-ChildItem "$env:ProgramFiles\Blender Foundation\Blender *\blender.exe" |
            Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
    }
    & $blender -b --factory-startup -t 4 --python-exit-code 1 -P tools/lod.py
    Assert-ToolSuccess
    & $blender -b --factory-startup -t 4 --python-exit-code 1 -P tools/cabin.py
    Assert-ToolSuccess
    python tools/trim.py
    Assert-ToolSuccess
    python tools/cook.py
    Assert-ToolSuccess
}
if ($Cook -or $Photos) {
    if (!$env:LIBCLANG_PATH) {
        $clang = Get-ChildItem "$HOME\opt\llvm-*\*\bin\libclang.dll" -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending | Select-Object -First 1
        if ($clang) { $env:LIBCLANG_PATH = $clang.DirectoryName }
    }
}
if ($Cook) {
    cargo run --locked --manifest-path tools/encode/Cargo.toml --release --target x86_64-pc-windows-msvc --target-dir target -- cover atlas scenery interiors
    Assert-ToolSuccess
}

foreach ($shader in 'world.vert','world.frag','lit.vert','lit.frag','shadow.vert','wide.vert','post.vert','fxaa.frag','nearest.frag') {
    $source = $shader.Replace('lit.', 'world.').Replace('wide.', 'shadow.')
    $defines = @()
    if ($shader.StartsWith('lit.')) { $defines += '-DSUN' }
    if ($shader.StartsWith('wide.')) { $defines += '-DWIDE' }
    glslc --target-env=vulkan1.3 --target-spv=spv1.6 -Os @defines -o "game/$shader.spv" "shaders/$source"
    Assert-ToolSuccess
    spirv-val --target-env vulkan1.3 "game/$shader.spv"
    Assert-ToolSuccess
}
python tools/build_wasm.py
Assert-ToolSuccess
python tools/notices.py --check
Assert-ToolSuccess

if ($Record) {
    # Record with an undeclared pipeline set, keeping the shipped manifest intact on failure.
    $recordDir = New-Item -Force -ItemType Directory -Path target/record-source
    Copy-Item game\* $recordDir -Exclude 'pipelines.bin','manifest.json' -Force
    $manifest = Get-Content game/manifest.json -Raw | ConvertFrom-Json
    $manifest.PSObject.Properties.Remove('pipelines')
    [IO.File]::WriteAllText("$recordDir\manifest.json", ($manifest | ConvertTo-Json -Depth 5))
    & "$Zeus/zeus-cart" pack $recordDir -o target/pre.zcart
    Assert-ToolSuccess
    & "$Zeus\zeus2.exe" target/pre.zcart --headless --frames 5 --dev-saves --data target/record --record-pipelines target/pipelines.bin
    Assert-ToolSuccess
    Copy-Item target/pipelines.bin game/pipelines.bin
    $manifest | Add-Member -NotePropertyName pipelines -NotePropertyValue 'pipelines.bin'
    [IO.File]::WriteAllText("$PSScriptRoot\game\manifest.json", ($manifest | ConvertTo-Json -Depth 5))
}
if ($Photos) {
    python tools/photos.py --zeus $Zeus
    Assert-ToolSuccess
    cargo run --locked --manifest-path tools/encode/Cargo.toml --release --target x86_64-pc-windows-msvc --target-dir target -- annual
    Assert-ToolSuccess
}
$level = if ($Release) { 12 } else { 1 }
& "$Zeus/zeus-cart" pack game -o Supercar.zcart --level $level
Assert-ToolSuccess
& "$Zeus/zeus-cart" validate Supercar.zcart
Assert-ToolSuccess
