Add-Type -Namespace T -Name U -MemberDefinition @'
[DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, int flag, System.IntPtr extra);
[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern System.IntPtr FindWindow(string c, string t);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(System.IntPtr h);
[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr h, out uint p);
'@
function Press-Win { [T.U]::keybd_event(0x5B,0,1,[IntPtr]::Zero); Start-Sleep -Milliseconds 60; [T.U]::keybd_event(0x5B,0,3,[IntPtr]::Zero) }
function Get-Stato {
  $pidDavanti = 0; [void][T.U]::GetWindowThreadProcessId([T.U]::GetForegroundWindow(), [ref]$pidDavanti)
  $h = [T.U]::FindWindow([NullString]::Value, 'Trova')
  "Trova visibile: $([T.U]::IsWindowVisible($h)) | in primo piano: $((Get-Process -Id $pidDavanti).ProcessName)"
}
function Get-Peso($quando) {
  $p = Get-Process Trova
  $c0 = $p.CPU; Start-Sleep 20; $p.Refresh()
  $priv = (Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($p.Id)").WorkingSetPrivate
  "{0}: {1:N0} MB privati, CPU {2:N3}%" -f $quando, ($priv/1MB), (($p.CPU-$c0)/20/[Environment]::ProcessorCount*100)
}

