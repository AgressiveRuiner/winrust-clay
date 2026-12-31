# install.ps1 на подставной папке: замена работающего файла, возврат, повтор
$ErrorActionPreference = 'Stop'; $d = 'C:\fake'; New-Item $d, C:\inst -ItemType Directory -Force | Out-Null
Copy-Item desk-menu\* C:\inst; Copy-Item out\rust-explorer.exe C:\inst
[IO.File]::WriteAllBytes("$d\rust-explorer.exe", [IO.File]::ReadAllBytes("$PWD\out\rust-explorer.exe") + [byte[]](1, 2, 3))
$was = (Get-FileHash "$d\rust-explorer.exe").Hash; $new = (Get-FileHash out\rust-explorer.exe).Hash
$keep = Start-Process pwsh -PassThru -ArgumentList '-NoProfile', '-Command', 'while(1){ if (-not (Get-CimInstance Win32_Process -Filter \"Name=''rust-explorer.exe''\" | ? CommandLine -like ''*--folders*'')) { Start-Process C:\fake\rust-explorer.exe --folders }; Start-Sleep 3 }'
Start-Sleep 12
function State($t) { Write-Host "== $t"; Get-CimInstance Win32_Process -Filter "Name='rust-explorer.exe'" | Format-Table ProcessId, CommandLine -AutoSize; Get-ChildItem $d | Format-Table Name, Length }
State 'до'
$ps = 'powershell'; $a = '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', 'C:\inst\install.ps1', '-Dir', $d
$m = "$env:APPDATA\WinRust\desktop-menu-theme.txt"
& $ps @a; if ($LASTEXITCODE -or (Get-FileHash "$d\rust-explorer.exe").Hash -ne $new -or -not (Test-Path $m)) { throw 'не установилось' }
State 'после'; & $ps @a; if ($LASTEXITCODE) { throw 'повтор' }
& $ps @a -Rollback; if ($LASTEXITCODE -or (Get-FileHash "$d\rust-explorer.exe").Hash -ne $was -or (Test-Path $m)) { throw 'не вернулось' }
State 'возврат'
& $ps @a; if ($LASTEXITCODE -or (Get-FileHash "$d\rust-explorer.exe").Hash -ne $new) { throw 'второй раз не встало' }
Stop-Process -Id $keep.Id; Get-Process rust-explorer | Stop-Process -Force; Write-Host ' ok  установка и возврат'
