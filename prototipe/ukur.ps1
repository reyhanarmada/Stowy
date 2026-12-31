# Mengukur prototipe panel Stowy.
#   ukur.ps1 latensi [-Jumlah 50] [-Jeda 300] [-Hanya hangat,tidur]   panel akan muncul berulang; jangan mengetik
#   ukur.ps1 dingin                                                   lima kali buka aplikasi dari nol dengan profil yang sudah ada
#   ukur.ps1 memori  [-Tenang 20] [-Sampel 6]                          semua varian diukur bersamaan, tanpa pintasan
param(
  [Parameter(Mandatory)][ValidateSet('latensi', 'dingin', 'memori')][string]$Bagian,
  [int]$Jumlah = 50, [int]$Jeda = 300, [int]$Tenang = 20, [int]$Sampel = 6,
  [string[]]$Hanya = @('hangat', 'tidur', 'ulang'), [switch]$TanpaSolid
)
$ErrorActionPreference = 'Stop'
$Hanya = $Hanya -split ','  # powershell -File mengirim 'a,b' sebagai satu teks
$asing = $Hanya | Where-Object { $_ -notin 'hangat', 'tidur', 'ulang' }
if ($asing) { throw "Mode tidak dikenal: $asing" }
$exe = Join-Path $PSScriptRoot 'panel\target\release\stowy-panel.exe'
$tmp = Join-Path ([IO.Path]::GetTempPath()) "stowy-ukur-$PID"
New-Item -ItemType Directory -Force $tmp | Out-Null
$varian = foreach ($m in $Hanya) { foreach ($s in $false, $true) { if (-not ($s -and $TanpaSolid)) {
  [pscustomobject]@{ Mode = $m; Solid = $s; Nama = "$m-$(if ($s) {'solid'} else {'kaca'})" } } } }

function Start-Panel($v, $n) {
  $a = @('--mode', $v.Mode, '--uji', $n, '--jeda', $Jeda, '--hasil', "`"$tmp\$($v.Nama).json`"", '--data', "`"$tmp\$($v.Nama)`"")
  if ($v.Solid) { $a += '--solid' }
  $p = Start-Process $exe -ArgumentList $a -PassThru
  $null = $p.Handle  # tanpa ini ExitCode kosong di PowerShell 5.1
  $p
}
function Get-Persentil($x, $q) { $u = @($x | Sort-Object); $u[[math]::Max(0, [math]::Ceiling($q * $u.Count) - 1)] }
function Get-Pohon($semua, $akar) { $akar; foreach ($c in $semua | Where-Object ParentProcessId -eq $akar) { Get-Pohon $semua $c.ProcessId } }

$jalan = @()
try {
  if ($Bagian -eq 'latensi') {
    $hasil = foreach ($v in $varian) {
      $p = Start-Panel $v $Jumlah; $jalan = @($p)
      if (-not $p.WaitForExit(120000)) { throw "$($v.Nama) macet" }
      $r = Get-Content "$tmp\$($v.Nama).json" -Raw | ConvertFrom-Json
      $w = @($r.waktu_ms); if (-not $w) { throw "$($v.Nama): tidak ada sampel, gagal $($r.gagal)" }
      [pscustomobject]@{ Varian = $v.Nama; Sampel = $w.Count; Gagal = $r.gagal; 'Median ms' = Get-Persentil $w .5
        'p95 ms' = Get-Persentil $w .95; 'Maks ms' = ($w | Measure-Object -Maximum).Maximum; 'Profil baru ms' = $r.dingin_ms }
    }
  } elseif ($Bagian -eq 'dingin') {
    $v = $varian[0]; $w = foreach ($k in 0..5) {
      Remove-Item "$tmp\$($v.Nama).json" -ErrorAction SilentlyContinue
      $p = Start-Panel $v 0; $jalan = @($p); $jam = [Diagnostics.Stopwatch]::StartNew()
      while (-not (Test-Path "$tmp\$($v.Nama).json")) { if ($jam.Elapsed.TotalSeconds -gt 30) { throw 'macet' }; Start-Sleep -Milliseconds 100 }
      Start-Sleep -Milliseconds 200; $ms = (Get-Content "$tmp\$($v.Nama).json" -Raw | ConvertFrom-Json).dingin_ms
      Stop-Process -Id $p.Id -Force; Start-Sleep 2
      if ($k) { $ms }  # putaran 0 membuat profil baru, jadi tidak dihitung
    }
    $hasil = [pscustomobject]@{ Varian = $v.Nama; Sampel = $w.Count; 'Median ms' = Get-Persentil $w .5; 'Maks ms' = ($w | Measure-Object -Maximum).Maximum }
  } else {
    $jalan = @($varian | ForEach-Object { Start-Panel $_ 0 })
    Start-Sleep $Tenang
    $semua = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name
    $pohon = foreach ($p in $jalan) { , @(Get-Pohon $semua $p.Id) }
    function Get-Cpu($id) { (Get-Process -Id $id -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalSeconds } | Measure-Object -Sum).Sum }
    $cpu0 = $pohon | ForEach-Object { Get-Cpu $_ }; $jam = [Diagnostics.Stopwatch]::StartNew()
    $total = @{}; $host_ = @{}
    foreach ($k in 1..$Sampel) {
      Start-Sleep 5
      $ws = @{}; Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property IDProcess, WorkingSetPrivate | ForEach-Object { $ws[[int]$_.IDProcess] = $_.WorkingSetPrivate / 1MB }
      for ($i = 0; $i -lt $jalan.Count; $i++) {
        $total[$i] += , (($pohon[$i] | ForEach-Object { $ws[[int]$_] } | Measure-Object -Sum).Sum); $host_[$i] += , $ws[$jalan[$i].Id]
      }
    }
    $dtk = $jam.Elapsed.TotalSeconds
    $hasil = for ($i = 0; $i -lt $jalan.Count; $i++) {
      $m = $total[$i] | Measure-Object -Average -Minimum -Maximum
      [pscustomobject]@{ Varian = $varian[$i].Nama; Proses = $pohon[$i].Count; 'Rata MiB' = [math]::Round($m.Average, 1)
        'Min-Maks' = "$([math]::Round($m.Minimum,1))-$([math]::Round($m.Maximum,1))"; 'Host MiB' = [math]::Round(($host_[$i] | Measure-Object -Average).Average, 1)
        'Komit MiB' = [math]::Round((Get-Process -Id $pohon[$i] -ErrorAction SilentlyContinue | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB, 1)
        'CPU %' = [math]::Round(100 * ((Get-Cpu $pohon[$i]) - $cpu0[$i]) / $dtk / [Environment]::ProcessorCount, 3) }
    }
  }
  $hasil | Format-Table -AutoSize | Out-String -Width 160
} finally {
  $jalan | Where-Object { -not $_.HasExited } | Stop-Process -Force
  Start-Sleep 2
  Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
