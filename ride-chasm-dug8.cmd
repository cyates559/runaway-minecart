@echo off
rem detail-cost: the chasm, rock fine near every rail and in bigger pieces beyond, settled when it is dug: none of it changes.
cd /d "%~dp0"
echo The chasm, rock fine near every rail and in bigger pieces beyond, settled when it is dug: none of it changes.
echo The place is dug first; the window opens after about 20 seconds.
echo Slower and faster: Z and X; on a pad LB and RB.
target\ride\dug8\minecart.exe --place chasm --rock dug:8 %*
if errorlevel 1 pause
