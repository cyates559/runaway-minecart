@echo off
rem The endless new mine with more kinds of curve (round same-curves), to ride: double-click it.
cd /d "%~dp0"
set "MINECART_ROOT=%CD%"
echo.
echo   THE ENDLESS NEW MINE, WITH MORE KINDS OF CURVE
echo.
echo   New in it: every place has bends of its own sizes, bends drop away or flatten
echo   out, and bends tighten or open while you are in them.
echo   The same as in the ride you know: the rock, the supports, the crossovers, the jumps.
echo.
echo   Every start digs another mine. The window opens at once; the ride begins
echo   when the first places are dug, after about 10 to 40 seconds.
echo.
echo   Lean at a switch to leave by it. A red lantern ahead: that track is closed.
echo   Slower and faster: Z and X, or LB and RB. It starts at full speed.
echo   Esc, or Menu (Start) on the pad: the same mine again, a new one, or one by its seed.
echo   F8, or View (Back) on the pad: write a note.
echo.
rem What the game says goes into a file of its own for each start.
if not exist notes\playtest mkdir notes\playtest
set "LOG=notes\playtest\curves-%RANDOM%%RANDOM%.log"
start "" /b /wait /abovenormal target\ride\curves\minecart.exe --endless --vary all %* > "%LOG%" 2>&1
if errorlevel 1 echo The game ended with an error; it is written in %LOG%& pause
