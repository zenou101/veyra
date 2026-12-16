<#
Runs the C# guard and the Rust guard through the same real-Windows scenarios and compares exit codes.
It uses real named events, a real named mutex and real processes but NEVER lets either guard reach
ChangeDisplaySettings: every scenario that would revert uses a refused snapshot or a held lock.
#>
param(
    [string]$RustExe = "$PSScriptRoot\..\target\release\veyra-guard.exe",
    [string]$CSharpExe = "$PSScriptRoot\..\..\..\src\Veyra.DisplayGuard\bin\Debug\net10.0-windows\Veyra.DisplayGuard.exe"
)
$ErrorActionPreference = 'Stop'
$golden = Join-Path $PSScriptRoot '..\tests\golden\two-displays.json'
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("veyra-smoke-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $tmp | Out-Null

function Invoke-Guard($exe, $args_) {
    $p = Start-Process -FilePath $exe -ArgumentList $args_ -PassThru -WindowStyle Hidden
    return $p
}
function New-Snap($name, [scriptblock]$edit) {
    $path = Join-Path $tmp $name
    $text = Get-Content $golden -Raw
    if ($edit) { $text = & $edit $text }
    [IO.File]::WriteAllText($path, $text)
    return $path
}

$results = @()
foreach ($impl in @(@{n='csharp'; exe=$CSharpExe}, @{n='rust'; exe=$RustExe})) {
    $exe = (Resolve-Path $impl.exe).Path
    $me = $PID

    # 1. no arguments
    $p = Invoke-Guard $exe '--noop'; $p.WaitForExit(); $results += [pscustomobject]@{impl=$impl.n; scenario='no-args'; expect=2; got=$p.ExitCode; extra=''}

    # 2. confirmed: valid snapshot is deleted, display untouched
    $name = 'ev' + [guid]::NewGuid().ToString('N')
    $ev = New-Object Threading.EventWaitHandle($false, [Threading.EventResetMode]::ManualReset, "Local\Veyra.Confirm.$name")
    $snap = New-Snap "ok-$($impl.n).json" $null
    $p = Invoke-Guard $exe "--snapshot `"$snap`" --pid $me --confirm `"Local\Veyra.Confirm.$name`" --timeout 20000"
    Start-Sleep -Milliseconds 700; [void]$ev.Set(); $p.WaitForExit(15000) | Out-Null
    $results += [pscustomobject]@{impl=$impl.n; scenario='confirmed'; expect=0; got=$p.ExitCode; extra="snapshotDeleted=$(-not (Test-Path $snap))"}
    $ev.Dispose()

    # 3. timeout with a tampered snapshot: refused (3), snapshot kept, ~3 s
    $name = 'ev' + [guid]::NewGuid().ToString('N')
    $ev = New-Object Threading.EventWaitHandle($false, [Threading.EventResetMode]::ManualReset, "Local\Veyra.Confirm.$name")
    $snap = New-Snap "tamper-$($impl.n).json" { param($t) $t.Replace('165','60') }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $p = Invoke-Guard $exe "--snapshot `"$snap`" --pid $me --confirm `"Local\Veyra.Confirm.$name`" --timeout 3000"
    $p.WaitForExit(20000) | Out-Null; $sw.Stop()
    $results += [pscustomobject]@{impl=$impl.n; scenario='timeout-tampered'; expect=3; got=$p.ExitCode; extra=("elapsed={0:N1}s kept={1}" -f $sw.Elapsed.TotalSeconds, (Test-Path $snap))}
    $ev.Dispose()

    # 4. the app is already dead (pid that does not exist) with a tampered snapshot
    $name = 'ev' + [guid]::NewGuid().ToString('N')
    $ev = New-Object Threading.EventWaitHandle($false, [Threading.EventResetMode]::ManualReset, "Local\Veyra.Confirm.$name")
    $p = Invoke-Guard $exe "--snapshot `"$snap`" --pid 4000000 --confirm `"Local\Veyra.Confirm.$name`" --timeout 20000"
    $p.WaitForExit(15000) | Out-Null
    $results += [pscustomobject]@{impl=$impl.n; scenario='dead-app-tampered'; expect=3; got=$p.ExitCode; extra=''}
    $ev.Dispose()

    # 5. event missing and snapshot missing: refuses, never guesses
    $p = Invoke-Guard $exe "--snapshot `"$tmp\nope.json`" --pid $me --confirm `"Local\Veyra.Confirm.missing`" --timeout 20000"
    $p.WaitForExit(15000) | Out-Null
    $results += [pscustomobject]@{impl=$impl.n; scenario='no-event-no-snapshot'; expect=3; got=$p.ExitCode; extra=''}

    # 6. display lock held by someone else: valid snapshot, revert wanted, lock never granted (4), snapshot kept
    $mutex = New-Object Threading.Mutex($false, 'Local\Veyra.DisplayChange'); [void]$mutex.WaitOne()
    $snap6 = New-Snap "lock-$($impl.n).json" $null
    $p = Invoke-Guard $exe "--snapshot `"$snap6`" --pid 4000000 --confirm `"Local\Veyra.Confirm.missing`" --timeout 20000"
    $p.WaitForExit(20000) | Out-Null
    $results += [pscustomobject]@{impl=$impl.n; scenario='lock-held'; expect=4; got=$p.ExitCode; extra="snapshotKept=$(Test-Path $snap6)"}
    $mutex.ReleaseMutex(); $mutex.Dispose()
}

$results | Format-Table -AutoSize | Out-String | Write-Host
Remove-Item $tmp -Recurse -Force
$bad = $results | Where-Object { $_.expect -ne $_.got }
if ($bad) { Write-Host "MISMATCH"; $bad | Format-Table | Out-String | Write-Host; exit 1 }
Write-Host "PARITY OK: both guards agree on all $($results.Count / 2) scenarios"
