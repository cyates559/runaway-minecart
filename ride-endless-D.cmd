@echo off
rem The endless new mine with way D of round rock-support (timber on rock), the second try: double-click it.
cd /d "%~dp0"
set "MINECART_ROOT=%CD%"
set "MINECART_ROCK_RULE=bank=199,top=10,slope=0.5,rounds=5,feet=1"
set "MINECART_HOLD=legs,astride,lamps"
set "MINECART_LINES="
set "MINECART_TRESTLE_MAX="
echo.
echo   THE ENDLESS NEW MINE, WAY D: TIMBER ON ROCK (27 December)
echo.
echo   New since your ride with D:
echo    - Nearly all track is held now: bridges, trestles, arms from the wall.
echo    - No more single posts far down into a cleft.
echo    - Lamps on the trestles, so it is not so dark.
echo.
echo   A try, for you to judge:
echo    - Where one track runs close over another, a timber frame stands astride
echo      the lower one. It is a plain first shape; the real one is yours to design.
echo.
echo   Not right yet:
echo    - A few short pieces of track may still hang in the air (about 2 m in a km).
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
set "LOG=notes\playtest\endless-D-%RANDOM%%RANDOM%.log"
start "" /b /wait /abovenormal target\ride\endless-D\minecart.exe --endless %* > "%LOG%" 2>&1
if errorlevel 1 echo The game ended with an error; it is written in %LOG%& pause
