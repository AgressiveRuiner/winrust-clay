# «Глина» для программ, которые позволяют менять цвета своими настройками:
# Терминал Windows, Git Bash (mintty) и mpv. Ненайденные программы пропускаются.
#   powershell -ExecutionPolicy Bypass -File apps.ps1            включить
#   powershell -ExecutionPolicy Bypass -File apps.ps1 -Restore   вернуть как было
# Меняет только файлы настроек текущего пользователя. Прежние файлы лежат
# в %LOCALAPPDATA%\winrust-clay\apps-before до возврата.
param([switch]$Restore)
$ErrorActionPreference = 'Stop'

$store = Join-Path $env:LOCALAPPDATA 'winrust-clay\apps-before'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$terminals = @(
    'Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState\settings.json',
    'Packages\Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe\LocalState\settings.json',
    'Microsoft\Windows Terminal\settings.json'
) | ForEach-Object { Join-Path $env:LOCALAPPDATA $_ }
$mintty = Join-Path $env:USERPROFILE '.minttyrc'
$mpv = Join-Path $env:APPDATA 'mpv'

# Копия под именем из полного пути. Пустой файл .absent значит, что файла не было.
function Get-Copy($path) { Join-Path $store ($path -replace '[\\/:]+', '_') }

function Save-Copy($path) {
    $copy = Get-Copy $path
    if ((Test-Path "$copy.saved") -or (Test-Path "$copy.absent")) { return }
    New-Item $store -ItemType Directory -Force | Out-Null
    if (Test-Path $path) { Copy-Item $path "$copy.saved" } else { [IO.File]::WriteAllText("$copy.absent", '') }
}

function Write-Text($path, $text) { [IO.File]::WriteAllText($path, $text, $utf8) }

function Set-Field($object, $name, $value) {
    if ($object.PSObject.Properties[$name]) { $object.$name = $value }
    else { $object | Add-Member -NotePropertyName $name -NotePropertyValue $value }
}

# Список без прежней записи с именем «Глина» плюс новая запись.
function Add-Named($list, $item) { @(@($list) | Where-Object { $_ -and $_.name -ne $item.name }) + $item }

if ($Restore) {
    foreach ($path in $terminals + $mintty + (Join-Path $mpv 'mpv.conf') + (Join-Path $mpv 'clay.conf')) {
        $copy = Get-Copy $path
        if (Test-Path "$copy.saved") {
            Copy-Item "$copy.saved" $path -Force
            Remove-Item "$copy.saved"
        } elseif (Test-Path "$copy.absent") {
            if (Test-Path $path) { Remove-Item $path }
            Remove-Item "$copy.absent"
        } else { continue }
        "возвращено: $path"
    }
    return
}

$scheme = [pscustomobject][ordered]@{
    name = 'Глина'
    background = '#191919'; foreground = '#EFEFEF'; cursorColor = '#D97757'; selectionBackground = '#5A5A5A'
    black = '#303030'; red = '#E5695E'; green = '#6DBB72'; yellow = '#E0B15C'
    blue = '#7FA6D6'; purple = '#C58FC0'; cyan = '#6FB9B2'; white = '#D6D3CD'
    brightBlack = '#8A8A8A'; brightRed = '#FF8A80'; brightGreen = '#8FD694'; brightYellow = '#F0C97F'
    brightBlue = '#A3C2EA'; brightPurple = '#DDB0D9'; brightCyan = '#95D3CC'; brightWhite = '#FFFFFF'
}
$theme = [pscustomobject]@{
    name = 'Глина'
    window = [pscustomobject]@{ applicationTheme = 'dark'; useMica = $false }
    tab = [pscustomobject]@{ background = '#2A2A2AFF'; unfocusedBackground = '#191919FF' }
    tabRow = [pscustomobject]@{ background = '#191919FF'; unfocusedBackground = '#191919FF' }
}

foreach ($path in $terminals | Where-Object { Test-Path $_ }) {
    try { $settings = [IO.File]::ReadAllText($path) | ConvertFrom-Json } catch {
        Write-Warning "Терминал: в $path есть комментарии или ошибка, файл не изменён"
        continue
    }
    # В очень старых настройках profiles был просто списком.
    if ($settings.profiles -is [array] -or -not $settings.profiles) {
        Write-Warning "Терминал: незнакомый вид настроек, файл не изменён: $path"
        continue
    }
    Save-Copy $path
    Set-Field $settings 'schemes' ([object[]]@(Add-Named $settings.schemes $scheme))
    Set-Field $settings 'themes' ([object[]]@(Add-Named $settings.themes $theme))
    Set-Field $settings 'theme' $theme.name
    if (-not $settings.profiles.defaults) { Set-Field $settings.profiles 'defaults' ([pscustomobject]@{}) }
    Set-Field $settings.profiles.defaults 'colorScheme' $scheme.name
    # Своя схема профиля важнее общей.
    foreach ($p in @($settings.profiles.list)) { if ($p -and $p.PSObject.Properties['colorScheme']) { $p.colorScheme = $scheme.name } }
    Write-Text $path ($settings | ConvertTo-Json -Depth 64)
    "Терминал: $path"
}

if (Test-Path (Join-Path $env:ProgramFiles 'Git\usr\bin\mintty.exe')) {
    Save-Copy $mintty
    $colours = [ordered]@{
        ForegroundColour = $scheme.foreground; BackgroundColour = $scheme.background; CursorColour = $scheme.cursorColor
        Black = $scheme.black; BoldBlack = $scheme.brightBlack; Red = $scheme.red; BoldRed = $scheme.brightRed
        Green = $scheme.green; BoldGreen = $scheme.brightGreen; Yellow = $scheme.yellow; BoldYellow = $scheme.brightYellow
        Blue = $scheme.blue; BoldBlue = $scheme.brightBlue; Magenta = $scheme.purple; BoldMagenta = $scheme.brightPurple
        Cyan = $scheme.cyan; BoldCyan = $scheme.brightCyan; White = $scheme.white; BoldWhite = $scheme.brightWhite
    }
    $names = @($colours.Keys) + 'ThemeFile'
    $lines = @(if (Test-Path $mintty) { [IO.File]::ReadAllLines($mintty) | Where-Object { ($_ -split '=')[0].Trim() -notin $names } })
    $lines += $colours.GetEnumerator() | ForEach-Object { "$($_.Key)=$($_.Value)" }
    Write-Text $mintty (($lines -join "`n") + "`n")
    "Git Bash: $mintty"
}

if (Test-Path $mpv) {
    $conf = Join-Path $mpv 'mpv.conf'; $clay = Join-Path $mpv 'clay.conf'
    Save-Copy $conf; Save-Copy $clay
    Write-Text $clay (@(
        '# Цвета «Глины»: https://github.com/AgressiveRuiner/winrust-clay'
        'background-color="#191919"'
        'osd-color="#EFEFEF"'
        'script-opts-append="osc-background_color=#191919"'
        'script-opts-append="osc-timecode_color=#EFEFEF"'
        'script-opts-append="osc-title_color=#EFEFEF"'
        'script-opts-append="osc-time_pos_color=#D97757"'
        'script-opts-append="osc-buttons_color=#EFEFEF"'
        'script-opts-append="osc-top_buttons_color=#EFEFEF"'
        'script-opts-append="osc-small_buttonsL_color=#EFEFEF"'
        'script-opts-append="osc-small_buttonsR_color=#EFEFEF"'
        'script-opts-append="osc-held_element_color=#D97757"'
    ) -join "`n")
    $include = 'include="~~/clay.conf"'
    $text = if (Test-Path $conf) { [IO.File]::ReadAllText($conf) } else { '' }
    # В начале файла: свои настройки ниже остаются главнее, и строка не попадёт в чей-то [профиль].
    if (-not $text.Contains($include)) { Write-Text $conf ($include + "`n" + $text) }
    "mpv: $conf"
}
