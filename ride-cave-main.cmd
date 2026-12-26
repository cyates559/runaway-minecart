@echo off
rem detail-cost: the cave, as it is now: rock far off is drawn in bigger pieces and changes as you come nearer.
cd /d "%~dp0"
echo The cave, as it is now: rock far off is drawn in bigger pieces and changes as you come nearer.
echo The place is dug first; the window opens after about 20 seconds.
echo Slower and faster: Z and X; on a pad LB and RB.
target\ride\main\minecart.exe --place cave --rock main %*
if errorlevel 1 pause
