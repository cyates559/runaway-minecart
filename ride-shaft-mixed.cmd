@echo off
rem rock-mixed: the shaft with bigger rock mixed in, without the slab that hung beside the track.
cd /d "%~dp0"
set "MINECART_ROOT=%CD%"
echo The shaft, bigger rock mixed in, mended: no slab of rock hangs in the air at 609 m.
echo The place is dug first; the window opens after about 20 seconds.
echo Slower and faster: Z and X; on a pad LB and RB.
target\ride\slab\minecart.exe --place shaft --rock mix:100 %*
if errorlevel 1 pause
