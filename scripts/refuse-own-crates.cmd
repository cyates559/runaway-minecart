@echo off
rem For scripts\shared-libs.ps1 -Publish: stands in for the compiler of our own crates
rem (RUSTC_WORKSPACE_WRAPPER), so that cargo --keep-going compiles every library and nothing of ours.
rem Cargo asks the compiler about itself (-vV, a crate named ___): answered. Our own crates: refused.
echo %* | findstr /C:"-vV" /C:"--crate-name ___" >nul || exit /b 1
%*
