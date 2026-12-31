# Меню рабочего стола на чистой Windows сервера GitHub: щелчки, действия, снимки. На своём компьютере не запускать.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Shots)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Только для сервера GitHub' }
New-Item $Shots -ItemType Directory -Force | Out-Null
$Shots = (Resolve-Path $Shots).Path; $Exe = (Resolve-Path $Exe).Path
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace W -Name U -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);
[DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassNameW(IntPtr h, System.Text.StringBuilder b, int n);
[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr p, IntPtr a, string c, string t);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
[DllImport("user32.dll")] public static extern int GetMenuItemCount(IntPtr m);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetMenuStringW(IntPtr m, uint i, System.Text.StringBuilder b, int n, uint f);
[DllImport("user32.dll")] public static extern bool GetMenuItemRect(IntPtr h, IntPtr m, uint i, out R r);
public struct R { public int L, T, Rt, B; }
'@
[W.U]::SetProcessDPIAware() | Out-Null
$bad = [System.Collections.Generic.List[string]]::new()
function Check([string]$what, [bool]$ok) { Write-Host "$(if ($ok) { 'ok ' } else { '!!!' }) $what"; if (-not $ok) { $bad.Add($what) } }
function Shot([string]$n) {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($i); $g.CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$Shots\$n.png")
}
function PMove([int]$x, [int]$y) { [W.U]::SetCursorPos($x, $y) | Out-Null; [W.U]::mouse_event(1, 0, 0, 0, 0); Start-Sleep -m 80 }
function RClick([int]$x, [int]$y) { PMove $x $y; [W.U]::mouse_event(8, 0, 0, 0, 0); Start-Sleep -m 60; [W.U]::mouse_event(16, 0, 0, 0, 0); Start-Sleep -m 1200 }
function LClick([int]$x, [int]$y) { PMove $x $y; [W.U]::mouse_event(2, 0, 0, 0, 0); Start-Sleep -m 60; [W.U]::mouse_event(4, 0, 0, 0, 0); Start-Sleep -m 900 }
function Key([byte]$k) { [W.U]::keybd_event($k, 0, 0, 0); Start-Sleep -m 40; [W.U]::keybd_event($k, 0, 2, 0); Start-Sleep -m 500 }
function MenuWindows { $h = [IntPtr]::Zero; while (($h = [W.U]::FindWindowExW([IntPtr]::Zero, $h, '#32768', [NullString]::Value)) -ne [IntPtr]::Zero) { if ([W.U]::IsWindowVisible($h)) { $h } } }
function Menus { # строки всех открытых меню: имя -> середина и чьё
    $r = [ordered]@{}
    foreach ($h in @(MenuWindows)) {
        $o = 0; [W.U]::GetWindowThreadProcessId($h, [ref]$o) | Out-Null
        $m = [W.U]::SendMessageW($h, 0x1E1, 0, 0)
        for ($i = 0; $i -lt [W.U]::GetMenuItemCount($m); $i++) {
            $t = New-Object System.Text.StringBuilder 200; [W.U]::GetMenuStringW($m, $i, $t, 200, 0x400) | Out-Null
            $q = New-Object W.U+R; [W.U]::GetMenuItemRect([IntPtr]::Zero, $m, $i, [ref]$q) | Out-Null
            if ("$t") { $r["$t"] = @([int](($q.L + $q.Rt) / 2), [int](($q.T + $q.B) / 2), $o) }
        }
    }
    $r
}
function Pick([string]$like) {
    $m = Menus; $k = $m.Keys | Where-Object { $_ -like $like } | Select-Object -First 1
    if (-not $k) { Check "строка «$like» есть (есть: $($m.Keys -join ', '))" $false; return }
    LClick $m[$k][0] $m[$k][1]
}
function Front { $b = New-Object System.Text.StringBuilder 64; [W.U]::GetClassNameW([W.U]::GetForegroundWindow(), $b, 64) | Out-Null; "$b" }

$desk = [Environment]::GetFolderPath('Desktop')
Get-ChildItem $desk | Format-Table Name
# Вид «Глина»
$shared = "$env:ProgramData\WinRust"; New-Item $shared, "$env:APPDATA\WinRust" -ItemType Directory -Force | Out-Null
[IO.File]::WriteAllText("$shared\style.txt", 'normal')
[IO.File]::WriteAllText("$shared\colors.txt", "bg=191919`nline=303030`nhover=2A2A2A`nactive=404040`naccent=D97757`ntext=EFEFEF`ndim=9C9C9C`n")
[IO.File]::WriteAllText("$env:APPDATA\topbar-icon-tiles.txt", '1')
Set-Content "$desk\note.txt" 'x'; New-Item "$desk\Box" -ItemType Directory -Force | Out-Null
Get-Process explorer -ErrorAction SilentlyContinue | Format-Table Id, StartTime
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2
Get-Process | Where-Object MainWindowHandle | ForEach-Object { [W.U]::ShowWindow($_.MainWindowHandle, 6) | Out-Null }
Start-Sleep 1
Shot '00-desk'
$p = Start-Process $Exe -ArgumentList '--desk-menu' -PassThru; Start-Sleep 3
Check 'процесс меню работает' (-not $p.HasExited)
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $x = [int]($b.Width / 2); $y = [int]($b.Height / 4)

RClick $x $y; Shot '01-empty'
$m = Menus; Write-Host ($m.Keys -join ' | ')
Check 'меню наше' ($m.Count -gt 6 -and @($m.Values)[0][2] -eq $p.Id)
Pick 'Refresh*'; Check 'после «Обновить» клавиатура у стола' ((Front) -in 'Progman', 'WorkerW')

# новая папка с именем
$before = @(Get-ChildItem $desk).Count
RClick $x $y; Pick 'New*'; Shot '05-new'; Pick 'New folder*'; Start-Sleep 2; Shot '06-naming'
[System.Windows.Forms.SendKeys]::SendWait('clay{ENTER}'); Start-Sleep 1
Check 'папка создана и названа' (Test-Path "$desk\clay")
Shot '07-named'

# значок: меню, переименование, удаление, отмена
$i = @(39, 620)
if ($i) {
    RClick $i[0] $i[1]; Shot '08-file'; Write-Host ((Menus).Keys -join ' | ')
    Pick 'Rename*'; Start-Sleep 1; [System.Windows.Forms.SendKeys]::SendWait('memo{ENTER}'); Start-Sleep 1
    Check 'переименован' (Test-Path "$desk\memo.txt")
        RClick $i[0] $i[1]; Pick 'Delete*'; Start-Sleep 2; Shot '09-deleted'
    Check 'удалён' (-not (Test-Path "$desk\memo.txt"))
    RClick $x $y; Pick 'Undo*'; Start-Sleep 2
    Check 'отмена вернула файл' (Test-Path "$desk\memo.txt")
        RClick $i[0] $i[1]; Pick 'Copy'; Write-Host 'буфер:' ([System.Windows.Forms.Clipboard]::GetDataObject().GetFormats() -join ', '); RClick $x $y; Shot '09b-paste'; Pick 'Paste*'; Start-Sleep 2
    Check 'копия вставлена' (@(Get-ChildItem $desk -Filter 'memo*').Count -eq 2)
    RClick $i[0] $i[1]; Pick 'Cut'; RClick 39 520; Pick 'Open'; Start-Sleep 3; [System.Windows.Forms.SendKeys]::SendWait('^v'); Start-Sleep 2
    Check 'вырезано и вставлено в папку' ((Test-Path "$desk\Box\memo.txt") -and -not (Test-Path "$desk\memo.txt"))
    [System.Windows.Forms.SendKeys]::SendWait('^z'); Start-Sleep 2; (New-Object -ComObject Shell.Application).Windows() | ForEach-Object { $_.Quit() }; Start-Sleep 1
    RClick $i[0] $i[1]; Pick 'Show more*'; Start-Sleep 3; Shot '10-file-more'; Key 27; Key 27
    # правая кнопка с перетаскиванием остаётся Проводнику
    PMove $i[0] $i[1]; [W.U]::mouse_event(8, 0, 0, 0, 0); Start-Sleep -m 100
    for ($s = 1; $s -le 12; $s++) { [W.U]::mouse_event(1, 20, -10, 0, 0); Start-Sleep -m 60 }
    [W.U]::mouse_event(16, 0, 0, 0, 0); Start-Sleep 1; Shot '11-right-drag'
    $m = Menus; Check 'перетаскивание правой кнопкой: меню Проводника' ($m.Count -gt 0 -and @($m.Values)[0][2] -ne $p.Id); Key 27
}
# меню оболочки закрывается щелчком мимо и щелчком по другому месту
RClick 39 35; Start-Sleep 1; LClick ($x - 200) ($y - 100); Check 'щелчок мимо закрывает меню корзины' (@(MenuWindows).Count -eq 0)
RClick 39 35; Start-Sleep 1; RClick ($x - 200) ($y - 100); $m = Menus; Check 'правый щелчок после меню корзины' ([bool]($m.Keys -like 'View*')); Key 27
$i = @(39, 35); if ($i) { RClick $i[0] $i[1]; Start-Sleep 2; Shot '12-bin'; $m = Menus; Write-Host ($m.Keys -join ' | '); Check 'корзина: меню наше' ($m.Count -gt 0 -and @($m.Values)[0][2] -eq $p.Id); Key 27; Check 'Esc закрывает меню корзины' (@(MenuWindows).Count -eq 0) }
$i = @(39, 520); if ($i) { RClick $i[0] $i[1]; Shot '13-folder'; Pick 'Open'; Start-Sleep 3; Shot '14-opened'; Check 'папка открылась' ((Front) -eq 'CabinetWClass'); (New-Object -ComObject Shell.Application).Windows() | ForEach-Object { $_.Quit() }; Start-Sleep 1 }
RClick $x $y; Pick 'Show more*'; Start-Sleep 3; Shot '15-more'; Key 27; Key 27
# второй щелчок закрывает первое меню и открывает новое
RClick $x $y; RClick ($x - 200) ($y - 100); Shot '16-second'; Check 'второй щелчок: одно меню' (@(MenuWindows).Count -eq 1); Key 27
# вид и порядок
RClick $x $y; $m = Menus
$k = $m.Keys | Where-Object { $_ -like 'View*' } | Select-Object -First 1; if ($k) { PMove $m[$k][0] $m[$k][1]; Start-Sleep 1; Shot '02-view' }
Pick 'Large*'; Start-Sleep 1; Shot '03-large'
RClick $x $y; Pick 'View*'; Pick 'Medium*'
RClick $x $y; $m = Menus; $k = $m.Keys | Where-Object { $_ -like 'Sort*' } | Select-Object -First 1; if ($k) { PMove $m[$k][0] $m[$k][1]; Start-Sleep 1; Shot '04-sort' }; Pick 'Item type*'
Start-Sleep 1; Shot '04-sorted'
RClick $x $y; Pick 'Open in Term*'; Start-Sleep 4; Shot '20-terminal'; Write-Host 'впереди:' (Front); Get-Process WindowsTerminal, cmd -ErrorAction SilentlyContinue | Format-Table Id, Name, StartTime
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2
RClick $x $y; Pick 'Display*'; Start-Sleep 5; Shot '21-display'; Write-Host 'впереди:' (Front); (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2
# клавиша меню
LClick $x $y; Key 0x5D; Start-Sleep 1; Shot '17-key'; $m = Menus; Check 'клавиша меню: наше' ($m.Count -gt 0 -and @($m.Values)[0][2] -eq $p.Id); Key 27
# Shift: меню Windows
[W.U]::keybd_event(16, 0, 0, 0); RClick $x $y; [W.U]::keybd_event(16, 0, 2, 0); Shot '18-shift'; $m = Menus; Check 'с Shift меню не наше' (-not ($m.Count -gt 0 -and @($m.Values)[0][2] -eq $p.Id)); Key 27
Check 'процесс меню жив' (-not $p.HasExited)
Start-Process $Exe -ArgumentList '--desk-menu', 'stop' -Wait; Start-Sleep 1
Check 'остановлен по просьбе' ($p.HasExited)
RClick $x $y; Shot '19-windows'; Key 27
if ($bad.Count) { throw "Не сошлось:`n$($bad -join "`n")" }
