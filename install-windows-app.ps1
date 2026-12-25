# Rusty Player — Windows App Installer & Default Apps Registration
# Installs rusty-player.exe into %LOCALAPPDATA%\Programs\RustyPlayer,
# registers file associations for Windows "Default Apps" & "Open with",
# adds Installed Apps (Uninstall) entry, and creates Start Menu + Desktop shortcuts.

$ErrorActionPreference = "Stop"

$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\RustyPlayer"
$GuiExe = Join-Path $InstallDir "rusty-player.exe"
$CliExe = Join-Path $InstallDir "rusty-media.exe"
$IconFile = Join-Path $InstallDir "rusty-player.ico"
$Uninstaller = Join-Path $InstallDir "uninstall.ps1"

# Locate built binaries (prefer cargo bin or target/release)
$Candidates = @(
    (Join-Path $PSScriptRoot "target\release\rusty-player.exe"),
    (Join-Path $env:USERPROFILE ".cargo\bin\rusty-player.exe")
)
$SrcGui = $Candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $SrcGui) {
    throw "Could not find rusty-player.exe. Run 'cargo build --release' first."
}

$CliCandidates = @(
    (Join-Path $PSScriptRoot "target\release\rusty-media.exe"),
    (Join-Path $env:USERPROFILE ".cargo\bin\rusty-media.exe")
)
$SrcCli = $CliCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1

Write-Host "Installing Rusty Player to $InstallDir ..."
Stop-Process -Name "rusty-player" -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
Copy-Item -Path $SrcGui -Destination $GuiExe -Force
if ($SrcCli) {
    Copy-Item -Path $SrcCli -Destination $CliExe -Force
}
$SrcIco = Join-Path $PSScriptRoot "assets\rusty-player.ico"
if (Test-Path $SrcIco) {
    Copy-Item -Path $SrcIco -Destination $IconFile -Force
}
$IconRef = if (Test-Path $IconFile) { $IconFile } else { "`"$GuiExe`",0" }

# Add InstallDir to User PATH
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("PATH", "$InstallDir;$userPath", "User")
}

# Register ProgID, Application Capabilities, OpenWith, and Default Apps in HKCU
$Extensions = @(
    ".mp4", ".mkv", ".webm", ".avi", ".mov", ".wmv", ".flv", ".ts", ".m4v", ".mpg", ".mpeg",
    ".gif", ".mp3", ".wav", ".flac", ".ogg", ".opus", ".m4a", ".aac", ".aiff"
)
$ProgId = "RustyPlayer.MediaFile"
$AppKey = "HKCU:\Software\RustyPlayer"
$CapKey = "$AppKey\Capabilities"
$AssocKey = "$CapKey\FileAssociations"

# 1. ProgID (what executes when a media file is opened with Rusty Player)
New-Item -Path "HKCU:\Software\Classes\$ProgId" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId" -Name "(Default)" -Value "Rusty Player Media File"
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId" -Name "FriendlyTypeName" -Value "Rusty Player Media File"
New-Item -Path "HKCU:\Software\Classes\$ProgId\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId\DefaultIcon" -Name "(Default)" -Value $IconRef
New-Item -Path "HKCU:\Software\Classes\$ProgId\shell\open" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId\shell\open" -Name "FriendlyAppName" -Value "Rusty Player"
New-Item -Path "HKCU:\Software\Classes\$ProgId\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId\shell\open\command" -Name "(Default)" -Value "`"$GuiExe`" `"%1`""

# 2. Applications\rusty-player.exe (appears in Windows "Open with..." menu)
$AppClassKey = "HKCU:\Software\Classes\Applications\rusty-player.exe"
New-Item -Path $AppClassKey -Force | Out-Null
Set-ItemProperty -Path $AppClassKey -Name "FriendlyAppName" -Value "Rusty Player"
New-Item -Path "$AppClassKey\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "$AppClassKey\DefaultIcon" -Name "(Default)" -Value $IconRef
New-Item -Path "$AppClassKey\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$AppClassKey\shell\open\command" -Name "(Default)" -Value "`"$GuiExe`" `"%1`""
New-Item -Path "$AppClassKey\SupportedTypes" -Force | Out-Null

# 3. RegisteredApplications & Capabilities (makes Rusty Player appear in Settings -> Apps -> Default Apps!)
New-Item -Path $CapKey -Force | Out-Null
Set-ItemProperty -Path $CapKey -Name "ApplicationName" -Value "Rusty Player"
Set-ItemProperty -Path $CapKey -Name "ApplicationDescription" -Value "Fast, lightweight Rust media player with floating controls, 300% audio booster, and auto Picture-in-Picture."
Set-ItemProperty -Path $CapKey -Name "ApplicationIcon" -Value $IconRef

New-Item -Path $AssocKey -Force | Out-Null
foreach ($ext in $Extensions) {
    Set-ItemProperty -Path $AssocKey -Name $ext -Value $ProgId
    Set-ItemProperty -Path "$AppClassKey\SupportedTypes" -Name $ext -Value ""

    # Register in OpenWithProgids for every media extension
    $openWithKey = "HKCU:\Software\Classes\$ext\OpenWithProgids"
    New-Item -Path $openWithKey -Force | Out-Null
    New-ItemProperty -Path $openWithKey -Name $ProgId -PropertyType String -Value "" -Force | Out-Null
}

New-Item -Path "HKCU:\Software\RegisteredApplications" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "Rusty Player" -Value "Software\RustyPlayer\Capabilities"

# 4. App Paths (allows launching 'rusty-player' from Win+R Run dialog)
$AppPathKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\rusty-player.exe"
New-Item -Path $AppPathKey -Force | Out-Null
Set-ItemProperty -Path $AppPathKey -Name "(Default)" -Value $GuiExe
Set-ItemProperty -Path $AppPathKey -Name "Path" -Value $InstallDir

# 5. Create uninstaller script & register in Windows Settings -> Installed Apps (Add/Remove Programs)
$UninstallScriptContent = @"
`$ErrorActionPreference = 'SilentlyContinue'
Stop-Process -Name 'rusty-player' -Force
Remove-Item -Recurse -Force '$InstallDir'
Remove-Item -Force "`$env:USERPROFILE\Desktop\Rusty Player.lnk"
Remove-Item -Force "`$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Rusty Player.lnk"
Remove-Item -Recurse -Force 'HKCU:\Software\RustyPlayer'
Remove-Item -Recurse -Force 'HKCU:\Software\Classes\RustyPlayer.MediaFile'
Remove-Item -Recurse -Force 'HKCU:\Software\Classes\Applications\rusty-player.exe'
Remove-Item -Recurse -Force 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\rusty-player.exe'
Remove-ItemProperty -Path 'HKCU:\Software\RegisteredApplications' -Name 'Rusty Player'
Remove-Item -Recurse -Force 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\RustyPlayer'
Write-Host 'Rusty Player uninstalled.'
"@
Set-Content -Path $Uninstaller -Value $UninstallScriptContent -Encoding UTF8

$UninstallReg = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\RustyPlayer"
New-Item -Path $UninstallReg -Force | Out-Null
Set-ItemProperty -Path $UninstallReg -Name "DisplayName" -Value "Rusty Player"
Set-ItemProperty -Path $UninstallReg -Name "DisplayVersion" -Value "1.2.1"
Set-ItemProperty -Path $UninstallReg -Name "Publisher" -Value "Zaid (rusty-player)"
Set-ItemProperty -Path $UninstallReg -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $UninstallReg -Name "DisplayIcon" -Value $IconRef
Set-ItemProperty -Path $UninstallReg -Name "UninstallString" -Value "powershell.exe -ExecutionPolicy Bypass -File `"$Uninstaller`""
Set-ItemProperty -Path $UninstallReg -Name "NoModify" -Type DWord -Value 1
Set-ItemProperty -Path $UninstallReg -Name "NoRepair" -Type DWord -Value 1
$sizeKb = [int](((Get-Item $GuiExe).Length) / 1024)
Set-ItemProperty -Path $UninstallReg -Name "EstimatedSize" -Type DWord -Value $sizeKb

# 6. Create Start Menu & Desktop Shortcuts pointing to the installed app
$ws = New-Object -ComObject WScript.Shell
foreach ($lnkPath in @(
    (Join-Path $env:USERPROFILE "Desktop\Rusty Player.lnk"),
    (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Rusty Player.lnk")
)) {
    $lnk = $ws.CreateShortcut($lnkPath)
    $lnk.TargetPath = $GuiExe
    $lnk.WorkingDirectory = $env:USERPROFILE
    $lnk.IconLocation = $IconRef
    $lnk.Description = "Rusty Player — Fast Rust Media Player"
    $lnk.Save()
}

# 7. Notify Windows Explorer shell so Default Apps & file icons refresh immediately
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellNotify {
    [DllImport("shell32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@
[ShellNotify]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Host ""
Write-Host "Rusty Player installed & registered successfully!" -ForegroundColor Green
Write-Host "You can now select 'Rusty Player' in Windows Settings -> Apps -> Default Apps, or right-click any media file -> Open with -> Rusty Player."
