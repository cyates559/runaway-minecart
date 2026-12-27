@echo off
rem Way D of round rock-support with the two ideas of the user: lines over lines in fewer ways, more randomness in the rock: double-click it.
cd /d "%~dp0"
set "MINECART_ROOT=%CD%"
set "MINECART_ROCK_RULE=bank=199,top=10,slope=0.5,rounds=5,feet=1,vary=1"
set "MINECART_HOLD=legs,astride,lamps"
set "MINECART_LINES=apart=2"
set "MINECART_TRESTLE_MAX="
echo.
echo   WAY D WITH YOUR TWO IDEAS: LINES APART, ROCK LESS EVEN (27 December)
echo.
echo   The same as ride-endless-D, and beside that your two ideas, tried out:
echo    - The lines are laid so that one runs above another in fewer ways.
echo    - The rock under the timber is less even: higher and lower, steep and flat.
echo.
echo   The timber frame astride a lower track is a plain first shape here too.
echo   A few short pieces of track may still hang in the air.
echo.
echo   Its mines are laid differently, so a seed gives another mine here than in
echo   ride-endless-D.
echo.
echo   Every start digs another mine. The window opens at once; the ride begins
echo   when the first places are dug, after about 15 to 60 seconds.
echo.
echo   Lean at a switch to leave by it. A red lantern ahead: that track is closed.
echo   Slower and faster: Z and X, or LB and RB. It starts at 100 percent.
echo   Esc, or Menu (Start) on the pad: the same mine again, a new one, or one by its seed.
echo   F8, or View (Back) on the pad: write a note.
echo.
if not exist notes\playtest mkdir notes\playtest
set "LOG=notes\playtest\endless-D-ideas-%RANDOM%%RANDOM%.log"
start "" /b /wait /abovenormal target\ride\endless-D\minecart.exe --endless %* > "%LOG%" 2>&1
if errorlevel 1 echo The game ended with an error; it is written in %LOG%& pause
