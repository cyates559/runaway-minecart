Runaway Minecart - macOS build

Unzip and open "Runaway Minecart.app" (drag it to Applications first if you
like). It runs on Apple Silicon and Intel Macs, macOS 11 or later.

The app is not notarized, so the first time macOS says it "could not verify"
it and offers only Done. Click Done, then open System Settings > Privacy &
Security, scroll down to "Runaway Minecart was blocked" and click Open Anyway.
Or, in Terminal, from the folder the app is in:
    xattr -dr com.apple.quarantine "Runaway Minecart.app"
After that it opens with a double-click like any other app.

Lean with A/D or the stick, brake with S, Space or the left trigger.
R restarts the same seed, Esc pauses. A gamepad is recommended.

F8 (or the pad's Back button) flags a moment: the game freezes, you type a
line (Enter saves it, Back or B drops it), and it writes a screenshot and the state into
    ~/Library/Application Support/Runaway Minecart/notes/playtest/
(in Finder: Go > Go to Folder, paste that path). Send that folder to the
author with a line about what you saw.

From Terminal:
    "Runaway Minecart.app/Contents/MacOS/minecart" --seed 18     a specific ride
    "Runaway Minecart.app/Contents/MacOS/minecart" --help
