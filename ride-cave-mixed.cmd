@echo off
rem rock-mixed: the cave with bigger rock mixed in, without its flicker and black faces.
cd /d "%~dp0"
set "MINECART_ROOT=%CD%"
echo The cave, bigger rock mixed in, mended: big and small pieces now meet edge to edge.
echo The place is dug first; the window opens after about 20 seconds.
echo Slower and faster: Z and X; on a pad LB and RB.
target\ride\mended\minecart.exe --place cave --rock mix:100 %*
if errorlevel 1 pause
