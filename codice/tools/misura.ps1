param([int]$Secondi = 20)
# Somma memoria privata e CPU di ogni programma con tutti i suoi figli (WebView2 compresi).
function Get-Albero($nomi) {
  $tutti = Get-CimInstance Win32_Process
  $ids = @{}
  foreach ($p in $tutti) { if ($nomi -contains $p.Name) { $ids[[int]$p.ProcessId] = $true } }
  do {
    $nuovi = 0
    foreach ($p in $tutti) { if (-not $ids[[int]$p.ProcessId] -and $ids[[int]$p.ParentProcessId]) { $ids[[int]$p.ProcessId] = $true; $nuovi++ } }
  } while ($nuovi)
  @($ids.Keys)
}
$gruppi = [ordered]@{
  Trova     = 'Trova.exe'
  Windhawk  = 'windhawk.exe'
  Explorer  = 'explorer.exe'
  Everything = 'Everything.exe'
}
$core = [Environment]::ProcessorCount
foreach ($g in $gruppi.Keys) {
  $ids = Get-Albero $gruppi[$g]
  if (-not $ids) { "$g : non in esecuzione"; continue }
  $a = Get-Process -Id $ids -ErrorAction SilentlyContinue
  $cpu0 = ($a | Measure-Object CPU -Sum).Sum
  Start-Sleep -Seconds $Secondi
  $b = Get-Process -Id $ids -ErrorAction SilentlyContinue
  $cpu1 = ($b | Measure-Object CPU -Sum).Sum
  $priv = (Get-CimInstance Win32_PerfRawData_PerfProc_Process | Where-Object { $ids -contains [int]$_.IDProcess } | Measure-Object WorkingSetPrivate -Sum).Sum
  "{0} : {1} processi, {2:N0} MB privati, CPU {3:N2}%" -f $g, $b.Count, ($priv/1MB), (($cpu1-$cpu0)/$Secondi/$core*100)
}
