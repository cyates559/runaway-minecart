@echo off
rem The endless new mine with way D of round rock-support (timber on rock), rough, to ride: double-click it.
cd /d "%~dp0"
set "MINECART_ROOT=%CD%"
rem Way D. One dig for each place: this rule comes out the same however often it digs.
set "MINECART_ROCK_RULE=bank=99,top=10,slope=0.5,rounds=1"
set "MINECART_TRESTLE_MAX="
echo.
echo   THE ENDLESS NEW MINE, WAY D: TIMBER ON ROCK
echo.
echo   A rough try-out. What is not right yet:
echo    - It is darker: lamps are missing where the track is on tall timber.
echo    - Some track is held by nothing and hangs in the air,
echo      mostly where another track runs close below.
echo.
echo   Every start digs another mine. The window opens at once; the ride begins
echo   when the first places are dug, after about 10 to 40 seconds.
echo.
echo   Lean at a switch to leave by it. A red lantern ahead: that track is closed.
echo   Slower and faster: Z and X, or LB and RB. It starts at 60 percent.
echo   Esc, or Menu (Start) on the pad: the same mine again, a new one, or one by its seed.
echo   F8, or View (Back) on the pad: write a note.
echo.
if not exist notes\playtest mkdir notes\playtest
set "LOG=notes\playtest\endless-D-%RANDOM%%RANDOM%.log"
start "" /b /wait /abovenormal target\ride\endless-D\minecart.exe --endless %* > "%LOG%" 2>&1
if errorlevel 1 echo The game ended with an error; it is written in %LOG%& pause
