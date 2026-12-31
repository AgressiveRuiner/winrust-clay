# Меню рабочего стола WinRust: ставит rust-explorer.exe из этой папки. -Rollback возвращает как было.
param([switch]$Rollback, [string]$Dir = "$env:ProgramFiles\rust-explorer", [int]$Wait = 40)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot; $exe = "$Dir\rust-explorer.exe"; $old = "$here\rust-explorer.before.exe"
$marker = "$env:APPDATA\WinRust\desktop-menu-theme.txt"; $made = "$here\marker-made.txt"
function Log($t) { $l = "$(Get-Date -f 'HH:mm:ss') $t"; Write-Host $l; Add-Content "$here\install.log" $l -Encoding UTF8 }
function Sha($p) { (Get-FileHash $p).Hash.Substring(0, 8) }
function Running($arg) { Get-CimInstance Win32_Process -Filter "Name='rust-explorer.exe'" | Where-Object { $_.CommandLine -like "*$arg*" } }
function Put($from) { # запущенный файл нельзя переписать, но можно отодвинуть: открытые окна папок остаются жить
    $aside = "$exe.old-$(Get-Date -f 'yyyyMMddHHmmss')"
    Move-Item $exe $aside
    try { Copy-Item $from $exe } catch { Move-Item $aside $exe -Force; throw }
    if ((Get-FileHash $from).Hash -ne (Get-FileHash $exe).Hash) { Move-Item $aside $exe -Force; throw 'копия не совпала' }
    Remove-Item "$exe.old-*" -ErrorAction SilentlyContinue # занятые останутся до следующего раза
}
function Restart-Watch { # только наш помощник без окон; rs-shell поднимает его сам
    Running '--desk-menu' | ForEach-Object { & $exe --desk-menu stop }
    Start-Sleep 1
    Running '--folders' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
}
function Wait-For($arg) { for ($i = 0; $i -lt $Wait; $i++) { if (Running $arg) { return $true }; Start-Sleep 1 }; $false }
function Undo {
    Running '--desk-menu' | ForEach-Object { & $exe --desk-menu stop }
    if (Test-Path $old) { Put $old }
    if (Test-Path $made) { Remove-Item $marker, $made -ErrorAction SilentlyContinue }
    Running '--folders' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
    $ok = Wait-For '--folders'
    Log "ВОЗВРАЩЕНО: rust-explorer $(Sha $exe), помощник папок работает: $ok"
}
if ($Rollback) { if (-not (Test-Path $old)) { Log 'возвращать нечего'; exit 1 }; Undo; exit 0 }
$new = "$here\rust-explorer.exe"
if ((Get-FileHash $new).Hash -eq (Get-FileHash $exe).Hash) { Log "уже стоит $(Sha $exe)"; exit 0 }
Copy-Item $exe $old -Force; Log "было $(Sha $exe), копия сохранена"
try {
    Put $new
    if (-not (Test-Path $marker)) { New-Item (Split-Path $marker) -ItemType Directory -Force | Out-Null; Set-Content $marker '1'; Set-Content $made '1' }
    Restart-Watch
    if (-not (Wait-For '--folders')) { throw 'помощник папок не поднялся' }
    if (-not (Wait-For '--desk-menu')) { throw 'меню рабочего стола не поднялось' }
    Log "УСТАНОВЛЕНО: rust-explorer $(Sha $exe)"
} catch { Log "ОШИБКА: $_"; Undo; exit 1 }
