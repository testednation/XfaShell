@echo off
setlocal
cd /d "%~dp0"

echo [XFA Shell Setup] Unregistering handlers...
if exist "x64\XfaShellExtension.dll" (
    regsvr32.exe /u /s "x64\XfaShellExtension.dll"
)
if exist "x86\XfaShellExtension.dll" (
    regsvr32.exe /u /s "x86\XfaShellExtension.dll"
    if exist "%SystemRoot%\SysWOW64\regsvr32.exe" (
        %SystemRoot%\SysWOW64\regsvr32.exe /u /s "x86\XfaShellExtension.dll"
    )
)

echo [XFA Shell Setup] Refreshing Windows Explorer...
taskkill /f /im prevhost.exe 2>nul
taskkill /f /im explorer.exe 2>nul
start explorer.exe

echo [XFA Shell Setup] Unregistered successfully!
pause
