# «Глина» для самой Windows: тёмный режим, терракотовый акцент, тёмно-серые заголовки окон.
#   powershell -ExecutionPolicy Bypass -File windows.ps1            включить
#   powershell -ExecutionPolicy Bypass -File windows.ps1 -Restore   вернуть как было
# Меняет только настройки текущего пользователя (HKCU), права администратора не нужны.
# Прежние значения лежат в %LOCALAPPDATA%\winrust-clay\windows-before.json до возврата.
param([switch]$Restore)
$ErrorActionPreference = 'Stop'

function Dword([uint32]$v) { [BitConverter]::ToInt32([BitConverter]::GetBytes($v), 0) }

$personalize = 'Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
$dwm = 'Software\Microsoft\Windows\DWM'
$accent = 'Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'
$colors = 'Control Panel\Colors'

# Оттенки акцента от светлого к тёмному. В тёмном режиме Windows красит кнопки и переключатели третьим
# с конца светлым оттенком (Light 2), поэтому #D97757 стоит именно на этом месте.
$palette = [byte[]](
    0xE8,0xA4,0x8C,0,  0xD9,0x77,0x57,0,  0xCE,0x6D,0x4D,0,  0xC1,0x5F,0x3C,0,
    0xA4,0x4E,0x31,0,  0x87,0x3F,0x27,0,  0x5E,0x2B,0x1A,0,  0x33,0xB9,0x3B,0)

# путь, имя, тип, значение. Цвета DWM и меню записаны как AABBGGRR, ColorizationColor как AARRGGBB.
$want = @(
    @($personalize, 'AppsUseLightTheme', 'DWord', 0),
    @($personalize, 'SystemUsesLightTheme', 'DWord', 0),
    @($personalize, 'ColorPrevalence', 'DWord', 0),
    @($dwm, 'ColorPrevalence', 'DWord', 1),
    @($dwm, 'AccentColor', 'DWord', (Dword 4280953386)),          # FF2A2A2A: заголовок активного окна
    @($dwm, 'AccentColorInactive', 'DWord', (Dword 4280229663)),  # FF1F1F1F: остальные окна
    @($dwm, 'ColorizationColor', 'DWord', (Dword 3301007164)),    # C4C15F3C
    @($dwm, 'ColorizationAfterglow', 'DWord', (Dword 3301007164)),
    @($accent, 'AccentPalette', 'Binary', $palette),
    @($accent, 'AccentColorMenu', 'DWord', (Dword 4282146753)),   # FF3C5FC1
    @($accent, 'StartColorMenu', 'DWord', (Dword 4281421476)),    # FF314EA4
    @('Control Panel\Desktop', 'AutoColorization', 'DWord', 0),
    @($colors, 'Hilight', 'String', '164 78 49'),
    @($colors, 'MenuHilight', 'String', '164 78 49'),
    @($colors, 'HotTrackingColor', 'String', '193 95 60')
)

$dir = Join-Path $env:LOCALAPPDATA 'winrust-clay'
$file = Join-Path $dir 'windows-before.json'
$hkcu = [Microsoft.Win32.Registry]::CurrentUser

function Set-Value($path, $name, $kind, $value) {
    $key = $hkcu.CreateSubKey($path)
    try { $key.SetValue($name, $value, [Microsoft.Win32.RegistryValueKind]$kind) } finally { $key.Close() }
}

# Открытые окна перечитывают цвета без выхода из системы.
function Update-Windows {
    if (-not ('Clay.Native' -as [type])) {
        Add-Type -Namespace Clay -Name Native -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern IntPtr SendMessageTimeoutW(IntPtr h, uint msg, IntPtr w, string l, uint flags, uint ms, out IntPtr r);
[DllImport("user32.dll")]
public static extern bool SetSysColors(int n, int[] index, int[] color);
'@
    }
    $key = $hkcu.OpenSubKey($colors)
    $index = @(); $value = @()
    foreach ($c in @(@(13, 'Hilight'), @(29, 'MenuHilight'), @(26, 'HotTrackingColor'))) {
        $rgb = "$($key.GetValue($c[1]))" -split ' '
        if ($rgb.Count -eq 3) { $index += $c[0]; $value += [int]$rgb[0] + 256 * [int]$rgb[1] + 65536 * [int]$rgb[2] }
    }
    $key.Close()
    if ($index.Count) { [void][Clay.Native]::SetSysColors($index.Count, [int[]]$index, [int[]]$value) }
    $r = [IntPtr]::Zero
    foreach ($area in 'ImmersiveColorSet', 'WindowsThemeElement') {
        [void][Clay.Native]::SendMessageTimeoutW([IntPtr]0xFFFF, 0x001A, [IntPtr]::Zero, $area, 2, 1000, [ref]$r)
    }
}

if ($Restore) {
    if (-not (Test-Path $file)) { throw "Возвращать нечего: нет файла $file" }
    foreach ($v in (Get-Content $file -Raw -Encoding UTF8 | ConvertFrom-Json)) {
        if ($null -eq $v.kind) {
            $key = $hkcu.OpenSubKey($v.path, $true)
            if ($key) { $key.DeleteValue($v.name, $false); $key.Close() }
        } elseif ($v.kind -eq 'Binary') {
            Set-Value $v.path $v.name 'Binary' ([Convert]::FromBase64String($v.value))
        } elseif ($v.kind -eq 'DWord') {
            Set-Value $v.path $v.name 'DWord' ([int]$v.value)
        } else {
            Set-Value $v.path $v.name $v.kind ([string]$v.value)
        }
    }
    Update-Windows
    Remove-Item $file
    'Прежние цвета Windows возвращены.'
    return
}

if (-not (Test-Path $file)) {   # повторный запуск не затирает настоящие прежние значения
    $before = foreach ($w in $want) {
        $kind = $null; $value = $null
        $key = $hkcu.OpenSubKey($w[0])
        if ($key) {
            if ($key.GetValueNames() -contains $w[1]) {
                $kind = "$($key.GetValueKind($w[1]))"
                $value = $key.GetValue($w[1])
                if ($kind -eq 'Binary') { $value = [Convert]::ToBase64String($value) }
            }
            $key.Close()
        }
        [pscustomobject]@{ path = $w[0]; name = $w[1]; kind = $kind; value = $value }
    }
    [void](New-Item -ItemType Directory -Force $dir)
    ConvertTo-Json @($before) | Set-Content $file -Encoding UTF8
}
foreach ($w in $want) { Set-Value $w[0] $w[1] $w[2] $w[3] }
Update-Windows
# После сообщения о смене цветов Windows сама записывает в DWM акцент из палитры, и заголовки становятся
# терракотовыми. Поэтому цвета DWM пишем ещё раз, пока они не останутся нашими; DWM подхватывает их сразу.
$mine = $want | Where-Object { $_[0] -eq $dwm }
$quiet = 0
for ($i = 0; $i -lt 20 -and $quiet -lt 4; $i++) {
    Start-Sleep -Milliseconds 500
    $key = $hkcu.OpenSubKey($dwm)
    $lost = @($mine | Where-Object { $key.GetValue($_[1]) -ne $_[3] })
    $key.Close()
    if ($lost.Count) { $quiet = 0 } else { $quiet++ }
    foreach ($w in $lost) { Set-Value $w[0] $w[1] $w[2] $w[3] }
}
if ($quiet -lt 4) { Write-Warning 'Windows продолжает менять цвет заголовков: они могут остаться терракотовыми.' }
"Готово. Вернуть как было: запустите этот файл с ключом -Restore. Прежние значения: $file"
