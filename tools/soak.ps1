# Accelerate two hours of driving into 7,201 pictures per case. Use this to
# exercise restarts and inspect memory, never to infer frame rate or sound quality.
param([string]$Zeus = "$PSScriptRoot\..\..\zeus2\target\release", [switch]$ReuseScenarios)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
if (!$ReuseScenarios) { & "$PSScriptRoot\bench.ps1" -Zeus $Zeus }
$folder = New-Item -ItemType Directory -Force -Path target\soak
foreach ($case in 'coast','retro-dualdash') {
    $data = Join-Path 'target\soak' ([guid]::NewGuid().ToString('N'))
    $report = "$data\report.json"
    $params = @("target\$case.zcart", '--headless', '--frames', 7201, '--fixed-step', 1000,
                '--dev-saves', '--data', $data, '--report', $report)
    $game = Start-Process "$Zeus\zeus2.exe" -ArgumentList $params -PassThru -WindowStyle Hidden -RedirectStandardError "$folder\$case.log" -RedirectStandardOutput "$folder\$case.txt"
    $null = $game.Handle
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $memory = @(
        while (!$game.WaitForExit(1000)) {
            $worker = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($game.Id) AND Name = 'zeus2.exe'"
            if ($worker) {
                [pscustomobject]@{
                    seconds = [math]::Round($clock.Elapsed.TotalSeconds, 2)
                    private_mib = [math]::Round(($worker | Measure-Object PrivatePageCount -Sum).Sum / 1MB, 2)
                }
            }
        }
    )
    $game.WaitForExit()
    if ($game.ExitCode -or !(Test-Path -LiteralPath $report)) { throw "Zeus failed on $case. See $folder\$case.log" }
    $r = Get-Content $report -Raw | ConvertFrom-Json
    Copy-Item -LiteralPath $report -Destination "$folder\$case.json" -Force
    if ($r.exit_status -ne 0 -or $r.errors -or $r.undeclared_pipelines -or $r.presented -ne 7201 -or $r.input_ticks -ne 864001) {
        throw "Inspect $report. Expected 864001 input ticks and 7201 pictures."
    }
    if ($memory.Count -lt 4) { throw "Could not sample the Zeus worker for $case" }
    $memory | Export-Csv -NoTypeInformation "$folder\$case.csv"
    $half = [int]($memory.Count / 2)
    $late = $memory[$half..($memory.Count-1)] | Measure-Object private_mib -Minimum -Maximum
    Write-Host "$case   $($r.input_ticks) ticks   worker private memory in second half $($late.Minimum) to $($late.Maximum) MiB"
}
