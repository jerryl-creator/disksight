# DiskSight terminal app installer: per-user, no administrator rights needed.
# Copies disksight.exe to %LOCALAPPDATA%\Programs\disksight, adds a Start
# menu shortcut and an entry in Settings > Apps > Installed apps.
# The DiskSight desktop app has its own installer (DiskSight.lnk, its own
# Installed apps entry), so the names here must stay apart from it.
$ErrorActionPreference = 'Stop'
$Version = '__VERSION__'
$src  = Split-Path -Parent $MyInvocation.MyCommand.Path
$dest = Join-Path $env:LOCALAPPDATA 'Programs\disksight'

if (Get-Process -Name 'disksight-gui', 'disksight' -ErrorAction SilentlyContinue) {
    Write-Host 'Please close DiskSight (terminal) and DiskSight Classic first, then run the installer again.' -ForegroundColor Yellow
    exit 1
}

$menu = [Environment]::GetFolderPath('Programs')
$uninst = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'

# 0.10 and earlier installed DiskSight Classic here, which 0.11 dropped:
# remove it (settings and health history stay; the DiskSight app uses them).
Remove-Item -Force -ErrorAction SilentlyContinue -Path (Join-Path $dest 'disksight-gui.exe')
Remove-Item -Force -ErrorAction SilentlyContinue -Path (Join-Path $menu 'DiskSight Classic.lnk')
Remove-Item -Force -Recurse -ErrorAction SilentlyContinue -Path (Join-Path $uninst 'disksight-classic')

# Up to 0.9 this install used the names the desktop app now has: take back
# the old shortcut and Installed apps entry, but only if they are ours.
$oldLnk = Join-Path $menu 'DiskSight.lnk'
if (Test-Path $oldLnk) {
    $shell0 = New-Object -ComObject WScript.Shell
    if ($shell0.CreateShortcut($oldLnk).TargetPath -like "$dest\*") { Remove-Item -Force $oldLnk }
}
$oldKey = Join-Path $uninst 'disksight'
if ((Test-Path $oldKey) -and ((Get-ItemProperty $oldKey).InstallLocation -eq $dest)) {
    Remove-Item -Force -Recurse $oldKey
}

# Before 0.8 the app was called diskscope: remove that install (settings
# and history move over on first start).
if (Get-Process -Name 'diskscope-gui', 'diskscope' -ErrorAction SilentlyContinue) {
    Write-Host 'Please close diskscope (the old version) first, then run the installer again.' -ForegroundColor Yellow
    exit 1
}
$old = Join-Path $env:LOCALAPPDATA 'Programs\diskscope'
Remove-Item -Force -Recurse -ErrorAction SilentlyContinue -Path $old
foreach ($n in 'diskscope.lnk', 'diskscope (terminal).lnk') {
    Remove-Item -Force -ErrorAction SilentlyContinue -Path (Join-Path $menu $n)
}
Remove-Item -Force -Recurse -ErrorAction SilentlyContinue -Path (Join-Path $uninst 'diskscope')

New-Item -ItemType Directory -Force -Path $dest | Out-Null
foreach ($f in 'disksight.exe', 'uninstall.ps1') {
    Copy-Item -Force -Path (Join-Path $src $f) -Destination $dest
}

# Start menu shortcut.
$shell = New-Object -ComObject WScript.Shell
$lnk = $shell.CreateShortcut((Join-Path $menu 'DiskSight (terminal).lnk'))
$lnk.TargetPath       = Join-Path $dest 'disksight.exe'
$lnk.WorkingDirectory = $dest
$lnk.IconLocation     = (Join-Path $dest 'disksight.exe') + ',0'
$lnk.Description      = 'Disk analyzer in the terminal'
$lnk.Save()

# Entry in Installed apps, so it can be removed like any other app.
$key = Join-Path $uninst 'disksight-terminal'
New-Item -Force -Path $key | Out-Null
$sizeKb = [int]((Get-ChildItem $dest | Measure-Object -Property Length -Sum).Sum / 1KB)
$values = @{
    DisplayName     = 'DiskSight (terminal)'
    DisplayVersion  = $Version
    Publisher       = 'DiskSight'
    DisplayIcon     = (Join-Path $dest 'disksight.exe')
    InstallLocation = $dest
    UninstallString = 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "' + (Join-Path $dest 'uninstall.ps1') + '"'
}
foreach ($k in $values.Keys) { Set-ItemProperty -Path $key -Name $k -Value $values[$k] }
Set-ItemProperty -Path $key -Name 'EstimatedSize' -Value $sizeKb -Type DWord
Set-ItemProperty -Path $key -Name 'NoModify' -Value 1 -Type DWord
Set-ItemProperty -Path $key -Name 'NoRepair' -Value 1 -Type DWord

Write-Host "DiskSight (terminal) $Version installed to $dest" -ForegroundColor Green
Write-Host 'Start it from the Start menu (DiskSight (terminal)). For health, surface scan and partitions, press ! inside it to restart as administrator.'
