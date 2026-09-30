@echo off
setlocal
cd /d "%~dp0"

echo [XFA Shell Setup] Detecting architecture...
if "%PROCESSOR_ARCHITECTURE%"=="AMD64" (
    echo Detected 64-bit Windows.
    set "DLL_PATH=x64\XfaShellExtension.dll"
) else (
    echo Detected 32-bit Windows.
    set "DLL_PATH=x86\XfaShellExtension.dll"
)

echo [XFA Shell Setup] Registering %DLL_PATH%...
regsvr32.exe /s "%DLL_PATH%"

if "%PROCESSOR_ARCHITECTURE%"=="AMD64" (
    if exist "x86\XfaShellExtension.dll" (
        echo [XFA Shell Setup] Registering 32-bit handler for 32-bit applications...
        %SystemRoot%\SysWOW64\regsvr32.exe /s "x86\XfaShellExtension.dll"
    )
)

echo [XFA Shell Setup] Refreshing Windows Explorer...
taskkill /f /im prevhost.exe 2>nul
taskkill /f /im explorer.exe 2>nul
start explorer.exe

echo [XFA Shell Setup] Registration complete!
pause
