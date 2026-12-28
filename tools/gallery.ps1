# Refresh the review page with unmodified 1280 by 720 desktop captures.
# The six original-* reference files are from the first release.
# The six 360ui-* references are from the first Super Retro build.
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
$dest = New-Item -ItemType Directory -Force -Path measurements\annual
foreach ($name in 'coast','grid','dash','night','home','showroom') {
    Copy-Item -LiteralPath "target\smoke\$name.png" -Destination $dest -Force
}
Copy-Item -LiteralPath 'target\smoke\dualdash.png' -Destination $dest -Force
foreach ($name in 'coast','grid','dash','night','home','dualdash') {
    Copy-Item -LiteralPath "target\smoke\retro-$name.png" -Destination $dest -Force
}
foreach ($id in 0..6) {
    Copy-Item -LiteralPath "target\press\plate$id.png" -Destination $dest -Force
}
foreach ($id in 0..7) {
    Copy-Item -LiteralPath "target\smoke\cabin$id.png" -Destination $dest -Force
}
# Keep the historical cutoff and patrol captures as reference pictures.
$images = New-Item -ItemType Directory -Force -Path measurements\images
foreach ($name in 'accessibility','xl-cockpit','xl-controls','xl-driver2','xl-showroom') {
    Copy-Item -LiteralPath "target\smoke\$name.png" -Destination $images -Force
}
$shadows = @{
    nearest = 'sharpsea'
    pcf = 'coast'
    single = 'singlesea'
    wide = 'farsea'
    after2967 = 'spire-far256-2967'
    after2968 = 'spire-far256-2968'
}
foreach ($entry in $shadows.GetEnumerator()) {
    Copy-Item -LiteralPath "target\smoke\$($entry.Value).png" -Destination "$images\$($entry.Key).png" -Force
}
