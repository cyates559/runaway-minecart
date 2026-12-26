@echo off
rem detail-cost: the cave, all the rock fine, always: none of it changes in front of you.
cd /d "%~dp0"
echo The cave, all the rock fine, always: none of it changes in front of you.
echo The place is dug first; the window opens after about 20 seconds.
echo Slower and faster: Z and X; on a pad LB and RB.
target\ride\fine\minecart.exe --place cave --rock fine %*
if errorlevel 1 pause
