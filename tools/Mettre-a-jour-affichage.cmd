@echo off
setlocal
set "NOVYDECK_UPDATE_DIR=%~dp0"
powershell.exe -NoProfile -Command "& ([scriptblock]::Create([IO.File]::ReadAllText((Join-Path $env:NOVYDECK_UPDATE_DIR 'Mettre-a-jour.ps1')))) -ApplicationOnly"
endlocal
