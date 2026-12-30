# Проверка целиком на чистой Windows (сервер GitHub): настоящий WinRust 0.9.0, установка всех частей,
# сверка файлов и настроек, возврат, снова сверка. На своём компьютере не запускать.
param([Parameter(Mandatory)][string]$Files, [Parameter(Mandatory)][string]$Shots)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Только для сервера GitHub: скрипт ставит и удаляет WinRust' }
$Files = (Resolve-Path $Files).Path
New-Item $Shots -ItemType Directory -Force | Out-Null
$setup = Join-Path $Files 'WinRust-Clay-Setup.exe'
$pf = $env:ProgramFiles
$sums = @{}
foreach ($l in Get-Content (Join-Path $Files 'SHA256SUMS.txt')) { $sums[$l.Substring(66)] = $l.Substring(0, 64) }

$bad = [System.Collections.Generic.List[string]]::new()
# Несовпадения копятся: один запуск показывает все сразу
function Bad([string]$what) { $bad.Add($what); Write-Host "!!! $what" }

function Setup([string]$verb, [string]$parts, [int]$want = 0) {
    $log = Join-Path $env:RUNNER_TEMP 'log.txt'
    Remove-Item $log -ErrorAction SilentlyContinue
    $p = Start-Process $setup -ArgumentList $verb, $parts, '--log', $log, '--from', "`"$Files`"" -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(240000)) { throw "$verb $parts не закончил за 4 минуты" }
    Write-Host "== $verb $parts -> $($p.ExitCode)"
    $text = @(Get-Content $log -Encoding utf8)
    $text | ForEach-Object { Write-Host "   $_" }
    if ($p.ExitCode -ne $want) { Bad "$verb ${parts}: код $($p.ExitCode), а нужен $want" }
    $text
}

function Shot([string]$name) {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($i)
    try { $g.CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save((Join-Path (Resolve-Path $Shots) "$name.png")) } catch { Write-Host "снимка нет: $_" }
}

$targets = @{
    'topbar\topbar.exe' = 'topbar.exe'; 'rust-explorer\rust-explorer.exe' = 'rust-explorer.exe'
    'rust-explorer\rs-shell.exe' = 'rs-shell.exe'; 'rs-search\rs-launcher.exe' = 'rs-launcher.exe'
    'rust-settings\rust-settings.exe' = 'rust-settings.exe'; 'wintools\wintools.exe' = 'wintools.exe'
}
$keys = @(
    @('HKCU:\Software\rs-shell', 'NativeDesktop'), @('HKCU:\Software\rs-shell', 'ReplaceExplorer'),
    @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\WinRust', 'AutoUpdateNotifyOnly'),
    @('HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers', "$pf\rust-explorer\rs-shell.exe"),
    @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'AppsUseLightTheme'),
    @('HKCU:\Software\Microsoft\Windows\DWM', 'AccentColor'),
    @('HKCU:\Control Panel\Desktop', 'Wallpaper'), @('HKCU:\Control Panel\Desktop', 'WallpaperStyle'),
    @('HKCU:\Control Panel\Colors', 'Hilight'),
    @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons', '29'),
    @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons', '3'),
    @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons', '77'),
    @('HKCU:\Software\Classes\Unknown\DefaultIcon', '')
)
$desk = [Environment]::GetFolderPath('Desktop')

function Snapshot {
    $s = [ordered]@{}
    foreach ($t in $targets.Keys) { $s[$t] = (Get-FileHash "$pf\$t").Hash }
    foreach ($k in $keys) { $s["$($k[0])\$($k[1])"] = "$((Get-Item $k[0] -ErrorAction SilentlyContinue)?.GetValue($k[1]))" }
    foreach ($f in @(Get-ChildItem "$env:ProgramData\WinRust\*.txt") + @(Get-ChildItem "$env:APPDATA\topbar-*.txt", "$env:APPDATA\WinRust\settings-*.txt" -ErrorAction SilentlyContinue)) {
        $s[$f.FullName] = Get-Content $f -Raw
    }
    $s['ярлык'] = (Get-FileHash "$desk\Notepad.lnk").Hash
    foreach ($n in 'ClipCopilot', 'TextCopilot', 'ClayPanel', 'Leveler', 'SharkPult') {
        $s[$n] = "$(Test-Path "$env:LOCALAPPDATA\Programs\$n\*.exe") $(Test-Path "$([Environment]::GetFolderPath('Programs'))\$n.lnk")"
    }
    $s
}

function Compare-All($a, $b) {
    foreach ($k in @($a.Keys) + @($b.Keys) | Select-Object -Unique) { if ("$($a[$k])" -ne "$($b[$k])") { "${k}: было [$($a[$k])], стало [$($b[$k])]" } }
}

# Стол и панель видны: программа может работать, а экран остаться чёрным
Add-Type -Namespace W -Name U -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
'@
function Seen([string]$class) { $h = [W.U]::FindWindowW($class, [NullString]::Value); $h -ne [IntPtr]::Zero -and [W.U]::IsWindowVisible($h) }
function Screen([string]$when) {
    $end = (Get-Date).AddSeconds(30)
    while ((Get-Date) -lt $end -and -not ((Seen 'topbar') -and (Seen 'Progman'))) { Start-Sleep 1 }
    Write-Host "экран, ${when}: панель $(Seen 'topbar'), стол $(Seen 'Progman')"
    if (-not (Seen 'topbar')) { Bad "${when}: панели не видно" }
    if (-not (Seen 'Progman')) { Bad "${when}: рабочего стола не видно" }
    Get-Content "$env:LOCALAPPDATA\rs-shell\log.txt" -Tail 15 -ErrorAction SilentlyContinue | Write-Host
}

# --- Без WinRust его части отказываются, а не портят что-нибудь
$text = Setup --install 'programs,look,folders' 1
if (@($text | Where-Object { $_ -like 'error*' }).Count -ne 3) { throw 'без WinRust должно быть три отказа' }

# --- Настоящий WinRust 0.9.0
$winrust = Join-Path $env:RUNNER_TEMP 'WinRust.exe'
Invoke-WebRequest https://github.com/HuhDept/WinRust/releases/download/v0.9.0/WinRust.exe -OutFile $winrust
if ((Get-FileHash $winrust).Hash -ne '4fe374a3b960cc1a7d1cdcf80cecb418960c457b2ee693be333e57c7cb8ec55d') { throw 'другой WinRust.exe' }
foreach ($plugin in 'rust-search', 'topbar', 'rust-settings', 'wintools', 'rust-explorer') {
    $p = Start-Process $winrust -ArgumentList 'install', $plugin, '--yes' -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(180000)) { throw "$plugin не поставился за 3 минуты" }
    "WinRust: $plugin -> $($p.ExitCode)"
}
"version.txt: $(Get-Content "$pf\WinRust\version.txt")"
$missing = $targets.Keys | Where-Object { -not (Test-Path "$pf\$_") }
if ($missing) { throw "WinRust не поставил: $missing" }

# --- Чужие значения, которые обязаны вернуться
$shell = New-Object -ComObject WScript.Shell
$s = $shell.CreateShortcut("$desk\Notepad.lnk"); $s.TargetPath = "$env:windir\notepad.exe"; $s.Save()
$layers = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers'
New-Item $layers -Force | Out-Null
New-ItemProperty $layers -Name "$pf\rust-explorer\rs-shell.exe" -Value '~ RUNASADMIN' -Force | Out-Null
# У свежего WinRust этой папки ещё нет: он создаёт её при первой перемене вида
New-Item "$env:ProgramData\WinRust" -ItemType Directory -Force | Out-Null
[IO.File]::WriteAllText("$env:ProgramData\WinRust\themes.txt", "Моя`tflat`t85`tbg=101010;`n")
[IO.File]::WriteAllText("$env:APPDATA\topbar-island-quiet.txt", '1')
Start-Process schtasks -ArgumentList '/run', '/tn', 'rs-overlay' -Wait -NoNewWindow
Start-Sleep 12
Get-Process topbar, reshell, rs-shell, rust-explorer, explorer -ErrorAction SilentlyContinue | Format-Table Name, Id, StartTime, Path -AutoSize | Out-String -Width 160
Screen 'до установки'
Shot 'before'
$before = Snapshot

# --- Всё сразу
Setup --install all | Out-Null
$after = Snapshot
foreach ($t in $targets.Keys) { if ($after[$t] -ne $sums[$targets[$t]]) { Bad "$t не тот файл" } }
$looks = Get-Content "$env:ProgramData\WinRust\themes.txt"
if ($looks.Count -ne 4 -or $looks[0] -notlike 'Моя*') { Bad "themes.txt: $looks" }
if ((Get-Content "$env:ProgramData\WinRust\style.txt") -ne 'dock') { Bad 'вид не включился' }
$same = @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\WinRust\AutoUpdateNotifyOnly',
    'HKCU:\Control Panel\Desktop\Wallpaper', 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons\29', 'HKCU:\Software\Classes\Unknown\DefaultIcon\', 'ярлык', 'ClipCopilot') |
    Where-Object { "$($before[$_])" -eq "$($after[$_])" }
if ($same) { Bad "не поменялось: $same" }
if ("$($after["HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers\$pf\rust-explorer\rs-shell.exe"])" -ne '') { Bad 'флаг администратора остался' }
Start-Sleep 12
$bar = Get-Process topbar -ErrorAction SilentlyContinue
Get-Process topbar, reshell, rs-shell, rust-explorer, explorer -ErrorAction SilentlyContinue | Format-Table Name, Id, StartTime, Path -AutoSize | Out-String -Width 160
if (-not $bar) { Bad 'панель не работает' }
if ($bar -and $bar[0].StartTime -lt (Get-Item "$pf\topbar\topbar.exe").LastWriteTime) { Bad 'работает прежняя панель' }
Screen 'после установки'
Shot 'after'
$p = Start-Process $setup -ArgumentList '--status', "$env:RUNNER_TEMP\status.txt" -Wait -PassThru
Get-Content "$env:RUNNER_TEMP\status.txt"
if (@(Get-Content "$env:RUNNER_TEMP\status.txt" | Where-Object { $_ -notlike '* On' }) -notmatch '^terminal') { Bad 'не всё отмечено как установленное' }

# --- Повторная установка не должна затереть прежнее
Setup --install all | Out-Null

# --- Назад
Setup --restore all | Out-Null
$diff = @(Compare-All $before (Snapshot))
if ($diff) { $diff; Bad 'вернулось не всё' }
else { 'Всё вернулось как было.' }
Start-Sleep 12
if (-not (Get-Process topbar -ErrorAction SilentlyContinue)) { Bad 'после возврата нет панели' }
Screen 'после возврата'
Shot 'restored'

# --- WinRust обновился: новое не трогаем
Setup --install programs | Out-Null
Copy-Item "$env:windir\System32\where.exe" "$env:RUNNER_TEMP\new.exe"
Rename-Item "$pf\wintools\wintools.exe" 'wintools.exe.old9'
Copy-Item "$env:RUNNER_TEMP\new.exe" "$pf\wintools\wintools.exe"
Set-Content "$pf\WinRust\version.txt" 'v0.9.1' -NoNewline
Setup --install programs 1 | Out-Null
Setup --restore programs | Out-Null
if ((Get-FileHash "$pf\wintools\wintools.exe").Hash -ne (Get-FileHash "$env:RUNNER_TEMP\new.exe").Hash) { Bad 'обновлённая программа заменена старой' }
if ((Get-FileHash "$pf\topbar\topbar.exe").Hash -ne $before['topbar\topbar.exe']) { Bad 'панель не вернулась' }

# --- Стол остался за Проводником Windows: тогда папки включаются двумя переключателями
$rs = 'HKCU:\Software\rs-shell'
Set-Content "$pf\WinRust\version.txt" 'v0.9.0' -NoNewline
Set-ItemProperty $rs ReplaceExplorer 0
Setup --install folders | Out-Null
$v = Get-ItemProperty $rs
if ($v.ReplaceExplorer -ne 1 -or $v.NativeDesktop -ne 1) { Bad 'папки не включились' }
Setup --restore folders | Out-Null
$v = Get-ItemProperty $rs
if ($v.ReplaceExplorer -ne 0 -or $null -ne $v.NativeDesktop) { Bad 'переключатели папок не вернулись' }

# --- Поверх прежнего выпуска: новое ставится и возвращается, и прежнее возвращается новым загрузчиком
$old = Join-Path $env:RUNNER_TEMP 'old.exe'
Invoke-WebRequest https://github.com/AgressiveRuiner/winrust-clay/releases/download/v0.1.1/WinRust-Clay-Setup.exe -OutFile $old
$was = Snapshot
foreach ($update in $false, $true) {
    $log = Join-Path $env:RUNNER_TEMP 'old.txt'
    $p = Start-Process $old -ArgumentList '--install', 'system-icons,desktop-icons,leveler', '--log', $log -Wait -PassThru
    Get-Content $log -Encoding utf8
    if ($p.ExitCode) { Bad "прежний выпуск: код $($p.ExitCode)" }
    if ($update) {
        Start-Process $setup -ArgumentList '--status', "$env:RUNNER_TEMP\status.txt" -Wait
        if (@(Get-Content "$env:RUNNER_TEMP\status.txt" | Where-Object { $_ -in 'system-icons Old', 'desktop-icons Old' }).Count -ne 2) { Bad 'обновление значков не предложено' }
        Setup --install 'system-icons,desktop-icons,leveler' | Out-Null
    }
    Setup --restore 'system-icons,desktop-icons,leveler' | Out-Null
    $diff = @(Compare-All $was (Snapshot))
    if ($diff) { $diff; Bad "поверх прежнего выпуска вернулось не всё, обновление: $update" }
}
if ($bad) { throw "Не сошлось: $($bad.Count)" }
'Готово.'
