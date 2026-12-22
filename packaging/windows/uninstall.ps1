# DiskSight terminal app uninstaller. Your settings in %APPDATA%\disksight
# and health history are kept.
$ErrorActionPreference = 'Stop'
$dest = Join-Path $env:LOCALAPPDATA 'Programs\disksight'

if (Get-Process -Name 'disksight-gui', 'disksight' -ErrorAction SilentlyContinue) {
    Write-Host 'Please close DiskSight (terminal) first, then uninstall again.' -ForegroundColor Yellow
    Read-Host 'Press Enter to exit' | Out-Null
    exit 1
}

$menu = [Environment]::GetFolderPath('Programs')
$uninst = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
# This install's names, and DiskSight Classic's from 0.10 and earlier.
foreach ($n in 'DiskSight (terminal).lnk', 'DiskSight Classic.lnk') {
    Remove-Item -Force -ErrorAction SilentlyContinue -Path (Join-Path $menu $n)
}
foreach ($k in 'disksight-terminal', 'disksight-classic') {
    Remove-Item -Force -Recurse -ErrorAction SilentlyContinue -Path (Join-Path $uninst $k)
}
# Names from 0.9 and earlier, which the DiskSight desktop app now uses:
# only remove them if they still point here.
$oldLnk = Join-Path $menu 'DiskSight.lnk'
if (Test-Path $oldLnk) {
    $shell = New-Object -ComObject WScript.Shell
    if ($shell.CreateShortcut($oldLnk).TargetPath -like "$dest\*") { Remove-Item -Force $oldLnk }
}
$oldKey = Join-Path $uninst 'disksight'
if ((Test-Path $oldKey) -and ((Get-ItemProperty $oldKey).InstallLocation -eq $dest)) {
    Remove-Item -Force -Recurse $oldKey
}

# This script runs from inside the install folder: remove it a moment
# after exiting.
Start-Process -WindowStyle Hidden -FilePath 'cmd.exe' -ArgumentList '/c', "timeout /t 2 /nobreak >nul & rmdir /s /q `"$dest`""
Write-Host 'DiskSight (terminal) was removed.' -ForegroundColor Green
