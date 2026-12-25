# Builds the Explorer context-menu DLL with the flags scripts\build-installer.ps1
# uses, then builds and runs the offline checks for its device flyout
# (app\shellext\shell_test.cpp). Needs MSVC and the Windows SDK, not Explorer.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\toolchain.ps1"
$repo = Split-Path $PSScriptRoot -Parent
$tools = Initialize-Toolchain
$out = "$repo\build\shellext-test"
New-Item -ItemType Directory -Force "$out\dll", "$out\test" | Out-Null

& $tools.Cl /nologo /utf-8 /O2 /EHsc /W4 /WX /LD /MT "$repo\app\shellext\shell.cpp" "/Fo$out\dll\\" "/Fe$out\nekodrop-shell.dll" `
  /link /DEF:"$repo\app\shellext\shell.def" shell32.lib ole32.lib shlwapi.lib advapi32.lib user32.lib
if ($LASTEXITCODE -ne 0) { throw "context menu DLL build failed ($LASTEXITCODE)" }

& $tools.Cl /nologo /utf-8 /EHsc /W4 /WX /MT "$repo\app\shellext\shell_test.cpp" "/Fo$out\test\\" "/Fe$out\shell_test.exe" `
  /link shell32.lib ole32.lib shlwapi.lib advapi32.lib user32.lib
if ($LASTEXITCODE -ne 0) { throw "context menu checks build failed ($LASTEXITCODE)" }

& "$out\shell_test.exe"
if ($LASTEXITCODE -ne 0) { throw "context menu checks failed ($LASTEXITCODE)" }
