# `obstacles`: new things in your way, designed by the user

Pane `obstacles` (Fable 5.2, high effort; worktree `X:\Games\minecart-obstacles`, branch `obstacles`), started 2026-12-24 from `notes/rounds/two-days.md`, section "obstacles". The plan's entry is `notes/PLAN.md`, "`obstacles`. New obstacles, designed by the user".

**The rule of this round:** the look of every new obstacle is the user's. The pane brings no look of its own and none from elsewhere, writes the user's words down as they say them, and draws those. Nothing is built in the game before the user has picked from sketches.

## Where it stands

- 2026-12-24: the facts looked up, the opening question put to the user in plain talk (below), the base of the sketch page drawn. **No answer yet.**
- Next: hear the user, ask about what their words leave open, draw two or three sketches of each obstacle, show the page.

## What the user has said before this round (their words, and where they are written)

Only these were put to the user as their own ideas.

- **The bite**, at a one-sided gap (DECISIONS 2026-12-18, a note at 13:01): *"I want the timber to be damaged or destroyed underneath the missing rail in this spot and I want bent segments of steel connected to the rail... like a big monster took a bite out of the whole track/frame assembly... this is more notes for a future round"*.
- **In the lanes** (DECISIONS 2026-12-23, after the first ride of the three lanes): *"Rocks. TNT. broken track... I can probably think of more as we go."* Later the same day, unasked: *"even better than TNT, a minecart  just filled to the brim with TNT"*.
- **Dead ends** (R6; `notes/OPEN_QUESTIONS-archive.md`, "Trap routes"): a Trap could end in many ways, *"a lot of different comic endings we could add later when we do more detailing"*. **The list that follows that quote in the archive (a collapsed roof, a flooded shaft, a cart graveyard, a drop into nothing) reads as a pane's, not the user's: it was not put to them as theirs.**
- **A stray minecart** (during R1; the archive, "Stray-cart obstacle"): one that crosses in front of the player's cart, or merges in and leaves by a dead end, *"it doesn't have to be a merge if that's too complex.... crossing would be simpler."* Something you slow down for; afterwards it leaves view or wrecks itself.
- **Out of the rock** (DECISIONS, after R7): *"we should attempt to work the obstacles more into the voxel system as we go, but that can be something I am more hands on with."*
- **A dead end is something placed in the way of a line**, and where a runaway cart starts (DECISIONS 2026-12-23): *"a dead end becomes something placed in the way of a track."*
- **New obstacles are to differ from what others have made** (DECISIONS 2026-12-23, "Obstacles, put right"): that is what *"stand out a bit more"* meant, not easier to see.
- **Who designs them** (DECISIONS 2026-12-23): *"I'd absolutely like to build more cute obstacles like that. I'll direct the creative process on that though, that's what the grilling is for... I just don't want to steal anyone's art"*.

## Facts for the grill (looked up 2026-12-24)

**What is in the way today** (`SPEC.md` 7.2; drawn by `crates/minecart/src/plugins/hazard_dress.rs`):

| Thing | How you get past | Hit |
|---|---|---|
| Beam high on a wall (above 0.78 m) | Two wheels, leaning away: the tub's rim swings under | Crash (`HitObstacle`) |
| Rock spur low on a wall (below 0.34 m) | Two wheels: the lifted wheels fly over | Crash |
| One rail missing, 6 to 20 m | Ride the other rail on two wheels | The wheels drop in |
| Full gap | Arrive fast enough; a lip throws the cart | Short landing |
| Buffer stop | Take the other way or lane | Crash (`HitBufferStop`); the ragdoll piles into it |
| Rockfall at a dead end | Take the other way | Crash (`HitRockfall`) |
| Runaway cart from behind | Do not stop | Rammed |

- **The moves a player has:** lean left or right (onto two wheels), brake, speed for a jump, the way taken at a switch, the lane. No duck, no jump on command.
- **Between 0.34 and 0.78 m nothing at the side can be dodged**: the tub's waist leaves no room (DECISIONS, R7). A side obstacle is low or high.
- **In the three lanes** only the buffer stop is used, with a red lantern (red always means closed), right after the place to change over (`STOPS_AT`, 40 m; the user: *"it should be like right after the switch"*). Three lanes at most. Which of the game's own obstacles work beside an open lane: `notes/rounds/yard-1.md`, second ride (missing rail: any lane; beam and spur: outer lanes on the wall's side; rockfall and full gap need work).
- **Standing rules, the user's:** there is always a way through and you see it in time to lean; an obstacle never forces a lean against a turn (in a curve it is on the outer side); on a bridge over a cavern there are gaps and nothing from the side; no Trap dead end in or within 25 m of a hall.
- **Seen in time** means `T_react` 3.0 s near the top down to 1.2 s deep, plus 0.8 s for a dodge: at 20 m/s that is 76 m down to 40 m. The fog caps a tell at 150 m.
- **An obstacle that is hit is a box in the section today** (`HazardKind::SideObstacle`, a rectangle; `Block` for a stop or a rockfall). A new shape needs its own outline tested against the leaning cart; the sketch program does that test from the first drawing (below).
- **Open, for the end of the round** (`notes/OPEN_QUESTIONS.md`): `CONTRIBUTING.md` names a new obstacle as an example of what a visitor may add. The user designs new ones themselves now: does the example stay?

**Sizes the sketches use** (all from the code; listed at the top of `scripts/obstacle-sketch.py`): rails 0.90 m apart, 0.12 m high; ties 1.3 m wide every 0.6 m; the gravel bed flat to 0.85 m and down to the floor 0.6 m under the rails; the cart 1.00 m wide and 1.10 m high over the rails, 1.30 m long (1.44 over the rim's steel), wheels 0.39 m across; timber 0.3 m square, a set's cap 3.45 m over the rails, its posts 1.9 m outside the track, a set every 4 m; lanes 2.7 m apart; the seat is the chase camera 5.8 m behind and 2.0 m above the cart.

## The grill

**Opening, in plain talk (2026-12-24).** The user was reminded of the ideas above and of what the game has, and asked: *when you picture the ride with more in your way, what do you see? Start with the one you would most like to ride first: what it looks like, where it stands, how you get past it, what happens when you hit it.*

**The user's answers:** none yet.

For each obstacle the user likes, write here, in their words: what it looks like; where it stands; how you get past it; what happens when you hit it. Then what their words leave open, which is where the sketches differ.

## The sketch page

`python scripts/obstacle-sketch.py` writes `screenshots/obstacles/index.html` and its pictures (not in git), in about 6 s. No packages: the script paints flat-shaded pictures itself.

- **Three views:** `side_view` (the cart travels to the right), `front_view` (along the track), `seat_view` (the chase camera). `top_view` is there for a plan.
- **A scene is a list of solids** in the track's coordinates (x right, y up from the top of the rails, z along). The game's things are functions: `track`, `lanes`, `tunnel`, `cart(phi_deg=...)`, `buffer_stop`. An obstacle is drawn from `box`, `bar`, `prism`, `hull2`.
- **The leaning cart:** `section_test(outlines, side)` puts an obstacle's outline in the section against the cart at rest, at the 25 degrees a dodge asks for and at 40 (the wobble room), with the game's own section (`track::section`). A sketch of anything passed on two wheels shows the result.
- **`--proof`** also writes `proof-<name>.png` with the drawn-over lines plotted into the picture, so a pane can read where the labels land without a browser.
- **The base, drawn 2026-12-24:** the cart on its track from the side; from the front with the two-wheel poses; the three lanes from the seat and from the front with today's buffer stop. Looked at as pictures: nothing floats or is cut off.
