# Exercise the actual cartridge with Zeus's scripted controller.
param([string]$Zeus = "$PSScriptRoot\..\..\zeus2\target\release", [switch]$Scenarios)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
Add-Type -AssemblyName System.Drawing
$artifacts = New-Item -ItemType Directory -Force -Path target\smoke
$saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
function Test-NativePanel($Image, $Reference, $Name, $X, $Y, $Width, $Height) {
    # Opaque panels should match the native picture even when the road behind them differs.
    for ($row = $Y; $row -lt $Y + $Height; $row++) {
        for ($col = $X; $col -lt $X + $Width; $col++) {
            if ($Image.GetPixel($col,$row).ToArgb() -ne $Reference.GetPixel($col,$row).ToArgb()) {
                throw "Expected a native overlay in $Name at $col, $row"
            }
        }
    }
}
function Test-RetroPixels([System.Drawing.Bitmap]$Bitmap, [string]$Name) {
    $case = $Name.Substring(6)
    $split = $case -in 'grid','dualdash','light'
    $native = [System.Drawing.Bitmap]::new("$artifacts\$case.png")
    try {
        if ($case -eq 'replay') {
            Test-NativePanel $Bitmap $native $Name 33 601 260 32
        } elseif ($case -eq 'pause') {
            Test-NativePanel $Bitmap $native $Name 121 93 1038 20
            return
        } else {
            $tops = if ($split) { 10,370 } else { 19 }
            foreach ($top in $tops) {
                Test-NativePanel $Bitmap $native $Name 22 $top 49 42
                Test-NativePanel $Bitmap $native $Name 1190 $top 68 42
            }
        }
    } finally { $native.Dispose() }
    # Check only rows clear of 720p overlays. A bilinear upscale breaks
    # the equality of adjacent scene pixels within a 2 x 2 block.
    $bounds = [System.Drawing.Rectangle]::new(0, 0, 1280, 720)
    $bits = $Bitmap.LockBits($bounds, 'ReadOnly', 'Format32bppArgb')
    $pixels = [int[]]::new(1280 * 720)
    try {
        if ($bits.Stride -ne 5120) { throw "Unexpected bitmap stride in $Name" }
        [Runtime.InteropServices.Marshal]::Copy($bits.Scan0, $pixels, 0, $pixels.Length)
    } finally { $Bitmap.UnlockBits($bits) }
    $edges = 0
    for ($y = 0; $y -lt 720; $y += 2) {
        if ($case -eq 'replay') {
            if ($y -ge 600) { continue }
        } elseif ($split) {
            if ($y % 360 -lt 80 -or $y % 360 -ge 268) { continue }
        } elseif ($y -lt 90 -or $y -ge 576) { continue }
        $row = $y * 1280
        for ($i = $row; $i -lt $row + 1280; $i += 2) {
            $p = $pixels[$i]
            if ($p -ne $pixels[$i+1] -or $p -ne $pixels[$i+1280] -or $p -ne $pixels[$i+1281]) {
                throw "Super Retro lost pixel doubling in $Name at pixel $i"
            }
            if ($i -gt $row -and $p -ne $pixels[$i-1]) { $edges++ }
        }
    }
    if ($edges -lt 1000) { throw "Missing image in $Name" }
    if ($split) {
        for ($i = 358*1280; $i -lt 362*1280; $i++) {
            if ($pixels[$i] -ne 0xff111a20) { throw "Split-screen seam in $Name at pixel $i" }
        }
    }
    if ($Name -eq 'retro-dash') {
        $mirror = $pixels[(50*1280+460)..(50*1280+820)] | Sort-Object -Unique
        if ($mirror.Count -lt 10) { throw "Empty cockpit mirror in $Name" }
    }
}
function Test-CartridgeFrame([string]$Name, [int]$Frames, [string]$Buttons, [string]$Cart = 'Supercar.zcart', [double]$Step = 16.666667, [switch]$RetroScene) {
    $report = Join-Path $artifacts "$Name.json"
    $image = Join-Path $artifacts "$Name.png"
    $controls = @()
    if ($Buttons) { $controls = @('--input', $Buttons) }
    & "$Zeus\zeus2.exe" $Cart --headless --frames $Frames --fixed-step $Step --dev-saves --data $saveRoot --screenshot $image --report $report @controls | Out-Null
    if ($LASTEXITCODE) { throw "Zeus failed on $Name" }
    $r = Get-Content $report -Raw | ConvertFrom-Json
    $bitmap = [System.Drawing.Bitmap]::new($image)
    try {
        if ($bitmap.Width -ne 1280 -or $bitmap.Height -ne 720) { throw "Incorrect picture size in $Name" }
        if ($RetroScene) { Test-RetroPixels $bitmap $Name }
    } finally { $bitmap.Dispose() }
    if ($r.errors -or $r.undeclared_pipelines -or $r.presented -ne $Frames -or ([regex]::Matches($r.log,'Atlas 7 mips')).Count -lt 4) {
        throw "Inspect $report"
    }
    Write-Host "$Name   $Frames frames   $([math]::Round($r.audio_peak, 3)) peak"
}
function Test-SpireShadow([string]$Case, [int]$Frame, [int]$X, [int]$Y, [int]$Width, [int]$Height) {
    # Advance in batches to the two consecutive 60 Hz pictures either side of
    # the old cutoff. Sample the interior of the same face, away from edges.
    $values = foreach ($n in $Frame, ($Frame + 1)) {
        $name = "spire-$Case-$n"
        $step = ($n - 1) * 1000.0 / (60 * 250)
        Test-CartridgeFrame $name 251 '' "target/$Case.zcart" $step
        $report = Get-Content "$artifacts\$name.json" -Raw | ConvertFrom-Json
        if ($report.input_ticks -ne 2 * $n - 1) { throw "Wrong simulation tick in $name" }
        $bitmap = [System.Drawing.Bitmap]::new("$artifacts\$name.png")
        try {
            $sum = 0
            for ($row = $Y; $row -lt $Y + $Height; $row++) {
                for ($col = $X; $col -lt $X + $Width; $col++) {
                    $pixel = $bitmap.GetPixel($col, $row)
                    $sum += [int]$pixel.R + $pixel.G + $pixel.B
                }
            }
            $sum / (3 * $Width * $Height)
        } finally {
            $bitmap.Dispose()
        }
    }
    $change = [math]::Abs($values[1] - $values[0])
    Write-Host "$Case frame $Frame   spire brightness change $([math]::Round($change,2)) / 255"
    if ($change -gt 10) { throw "Spire shadow changed abruptly in $Case at frame $Frame" }
}
& "$Zeus\zeus-cart.exe" validate Supercar.zcart
if ($LASTEXITCODE) { throw "Validation failed" }
Test-CartridgeFrame home 6 ''
Test-CartridgeFrame roadbook 16 '2:down,3:,4:down,5:,6:down,7:'
Test-CartridgeFrame annual 16 '2:up,3:,4:a,5:'
Test-CartridgeFrame showroom 80 '3:x,4:'
Test-CartridgeFrame controls 20 '3:y,4:'
Test-CartridgeFrame shadows 24 '2:up,3:,4:up,5:,6:up,7:,8:a,9:,10:up,11:,12:up,13:,14:up,15:,16:right,17:,18:up,19:,20:right,21:'
$saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
Test-CartridgeFrame handbrake 473 '2:a,3:,178:up,414:up+right+x'
Test-CartridgeFrame shoulder 511 '2:a,3:,178:up,410:up+right,451:up'
Test-CartridgeFrame pause 214 '2:a,3:,175:up,209:start,210:'
Test-CartridgeFrame race 520 '2:a,3:,175:up'
Test-CartridgeFrame cockpit 420 '2:a,3:,175:up,250:up+y,251:up'
$saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
Test-CartridgeFrame replay 400 '2:a,3:,159:up,363:start,364:,365:down,366:,368:a,369:,374:x,375:'
Test-CartridgeFrame archive 30 '2:up,3:,4:up,5:,6:a,7:'
Test-CartridgeFrame playback 95 '2:up,3:,4:up,5:,6:a,7:,9:a,10:,12:y,13:'
Test-CartridgeFrame split 360 '2:down,3:,4:down,5:,6:down,7:,8:down,9:,10:right,11:,12:up,13:,14:up,15:,16:up,17:,18:up,19:,20:a,21:,200:up'
# Enable the mode through Options, save, restart and switch it back off.
$saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
$toggle = '2:up,3:,4:up,5:,6:up,7:,8:a,9:,10:up,11:,12:up,13:,14:up,15:,16:up,17:,18:up,19:,20:right,21:'
Test-CartridgeFrame retro-options 24 $toggle
$saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
Test-CartridgeFrame retro-saved 30 "$toggle,22:b,23:"
Test-CartridgeFrame retro-home 6 ''
Test-CartridgeFrame retro-roadbook 16 '2:down,3:,4:down,5:,6:down,7:'
Test-CartridgeFrame retro-showroom 80 '3:x,4:'
Test-CartridgeFrame retro-annual 16 '2:up,3:,4:a,5:'
Test-CartridgeFrame retro-controls 20 '3:y,4:'
foreach ($case in 'home','roadbook','showroom','annual','controls') {
    $regular = (Get-Content "$artifacts\$case.json" -Raw | ConvertFrom-Json).image_sha256
    $retro = (Get-Content "$artifacts\retro-$case.json" -Raw | ConvertFrom-Json).image_sha256
    if ($regular -ne $retro) { throw "Super Retro changed the $case menu" }
}
Test-CartridgeFrame retro-pause 214 '2:a,3:,175:up,209:start,210:' -RetroScene
Test-CartridgeFrame retro-replay 400 '2:a,3:,159:up,363:start,364:,365:down,366:,368:a,369:' -RetroScene
Test-CartridgeFrame restore 30 "$toggle,22:b,23:"
Test-CartridgeFrame restored 6 ''
$nativeHash = (Get-Content "$artifacts\home.json" -Raw | ConvertFrom-Json).image_sha256
if ($nativeHash -ne (Get-Content "$artifacts\restored.json" -Raw | ConvertFrom-Json).image_sha256) {
    throw 'Switching Super Retro off did not restore native rendering'
}
# Check both ends of the regular save path, including a close while still
# editing settings. Compare against fresh boots with the same controller state.
$saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
Test-CartridgeFrame garage-cancel 20 '2:x,3:,4:right,5:,6:b,7:'
Test-CartridgeFrame garage-restored 6 ''
if ($nativeHash -ne (Get-Content "$artifacts\garage-restored.json" -Raw | ConvertFrom-Json).image_sha256) {
    throw 'Browsing the showroom and cancelling changed the selected car'
}
$access = '2:up,3:,4:up,5:,6:up,7:,8:a,9:,10:up,11:,12:up,13:,14:a,15:'
Test-CartridgeFrame accessibility 24 "$access,16:right,17:,18:right,19:"
Test-CartridgeFrame xl-home 6 ''
$largeHash = (Get-Content "$artifacts\xl-home.json" -Raw | ConvertFrom-Json).image_sha256
if ($nativeHash -eq $largeHash) { throw 'XL text did not persist after closing the game' }
Test-CartridgeFrame xl-controls 32 '2:y,3:,4:up,5:,6:up,7:,8:up,9:,10:up,11:,12:up,13:'
Test-CartridgeFrame xl-showroom 80 '3:x,4:,6:right,7:'
Test-CartridgeFrame xl-annual 16 '2:up,3:,4:a,5:'
Test-CartridgeFrame xl-mixer 34 "$access,16:up,17:,18:up,19:,20:a,21:,22:left,23:,24:b,25:,26:a,27:"
Test-CartridgeFrame xl-restored 6 ''
if ($largeHash -ne (Get-Content "$artifacts\xl-restored.json" -Raw | ConvertFrom-Json).image_sha256) {
    throw 'Changing engine volume altered the saved menu settings'
}
Test-CartridgeFrame xl-digital 34 "$access,16:down,17:,18:right,19:,20:down,21:,22:right,23:,24:down,25:,26:right,27:,28:b,29:"
Test-CartridgeFrame xl-cockpit 420 '2:a,3:,175:up,250:up+y,251:up'
Test-CartridgeFrame xl-restart 224 '2:a,3:,200:start,201:,202:down,203:,204:down,205:,206:a,207:'
Test-CartridgeFrame xl-resume 228 '2:a,3:,200:start,201:,202:up,203:,204:a,205:,206:a,207:,208:b,209:'
Test-CartridgeFrame xl-driver2 380 '2:down,3:,4:down,5:,6:down,7:,8:down,9:,10:right,11:,12:up,13:,14:up,15:,16:up,17:,18:up,19:,20:a,21:,200:up,363:start,364:,365:down,366:,368:a,369:,370:down,371:'
if ($Scenarios) {
    & "$PSScriptRoot\bench.ps1" -Zeus $Zeus
    foreach ($case in 'coast','duel','grid','dash','dashsimple','dashnear','light','night','ridge','harbor','canyon','big','small','flat','tall','pine','pcf','pcfhi','pcfsea','sharpsea','pcftwo','pcfridge','far256','far512','farsea','faroff','singlesea','dualdash','darkdash','splitpass') {
        $saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
        Test-CartridgeFrame $case 215 '' "target/$case.zcart"
    }
    # Compare the same Timberline Pass frame inside the mirror only. The
    # forward view changes with the shadow setting and could hide a regression.
    $mirrors = foreach ($case in 'dash','dashsimple','dashnear') {
        $bitmap = [System.Drawing.Bitmap]::new("$artifacts\$case.png")
        try {
            $samples = foreach ($y in 13..101) {
                foreach ($x in 457..822) { $bitmap.GetPixel($x, $y).ToArgb() }
            }
            $samples -join ','
        } finally { $bitmap.Dispose() }
    }
    if (($mirrors | Sort-Object -Unique).Count -ne 3) { throw 'Missing near or far shadows in the cockpit mirror' }
    foreach ($case in 'coast','grid','dash','night','dualdash','light') {
        $saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
        Test-CartridgeFrame "retro-$case" 215 '' "target/retro-$case.zcart" -RetroScene
    }
    # Sample only the instrument panel. Distinct scenery or speed alone
    # should not make the entire control group pass.
    $dashes = foreach ($id in 0..7) {
        $saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
        Test-CartridgeFrame "cabin$id" 258 '' "target/cabin$id.zcart"
        $bitmap = [System.Drawing.Bitmap]::new("$artifacts\cabin$id.png")
        try {
            $samples = foreach ($x in 302..1000) { $bitmap.GetPixel($x,605).ToArgb() }
            $samples -join ','
        } finally { $bitmap.Dispose() }
    }
    if (($dashes | Sort-Object -Unique).Count -ne 8) { throw 'Two cabin panels match' }
    $pictures = @{}
    foreach ($case in 'grid','small','big','flat','pcf','pcfhi','far256','far512','faroff') {
        $pictures[$case] = (Get-Content "$artifacts\$case.json" -Raw | ConvertFrom-Json).image_sha256
    }
    if ($pictures.grid -ne $pictures.pcf) { throw 'Default shadows differ from the 512 PCF setting' }
    if ($pictures.grid -ne $pictures.far256) { throw 'Default far shadow map differs from the 256 setting' }
    if (($pictures.Values | Sort-Object -Unique).Count -ne 7) { throw 'Shadow options should produce seven distinct pictures' }
    $coastHashes = foreach ($case in 'coast','singlesea','farsea','sharpsea') {
        (Get-Content "$artifacts\$case.json" -Raw | ConvertFrom-Json).image_sha256
    }
    if (($coastHashes | Sort-Object -Unique).Count -ne 4) { throw 'Far shadows are missing on the coast' }
    foreach ($case in 'far256','far512') {
        $saveRoot = Join-Path $artifacts ([guid]::NewGuid().ToString('N'))
        Test-SpireShadow $case 2744 498 429 32 57 # Player 2
        Test-SpireShadow $case 2967 443 72 31 49   # Player 1
    }
}
Write-Host "Screenshots and reports in $artifacts"
