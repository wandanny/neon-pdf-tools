@echo off
set "PATH=C:\msys64\mingw64\bin;%USERPROFILE%\.cargo\bin;%PATH%"
cargo build --release
copy /Y "target\release\neon-pdf-tools.exe" "neon-pdf-tools.exe" >nul
copy /Y "target\release\neon-pdf-tools-cli.exe" "neon-pdf-tools-cli.exe" >nul
