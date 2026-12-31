Runaway Minecart - Linux build

For 64-bit Intel and AMD PCs. Unpack it somewhere you can write to and run
minecart from the folder:
    tar xzf runaway-minecart-linux-x64.tar.gz
    cd runaway-minecart
    ./minecart

It needs a Vulkan graphics driver, which most desktop systems already have.
If the game says it finds no graphics adapter, install one: on Ubuntu and
Debian the package is mesa-vulkan-drivers (Intel and AMD cards); for an
NVIDIA card, use NVIDIA's own driver.

Gamepads have not been tested on Linux yet. If yours behaves oddly, please
tell the author which pad it is.

Lean with A/D or the stick, brake with S, Space or the left trigger.
Esc pauses; there, R (Y on the pad) rides the same mine again and N (X) a
new one. F11 or the pause menu's Display row
switches between a window, fullscreen windowed and fullscreen; the game
remembers the choice.

F8 (or the pad's Back button) flags a moment: the game freezes, you type a
line (Enter saves it, Back or B drops it), and it writes a screenshot and the
state into notes/playtest/ next to the game. Send that folder to the author
with a line about what you saw.

./minecart --seed 18           a specific ride
./minecart --window 1280x720
