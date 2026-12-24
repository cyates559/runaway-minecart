<!-- The builder critic on "places with crews", 2026-12-23, word for word. It judged an earlier text of the design; where it and notes/rounds/W2-third-look.md or DECISIONS disagree, those win. Files it names in v2/ are in ../test-mine/; the rest is gone. -->

# verdict
Yes, this can be built on real track, and it would give most of what the user pictured. I ran the test world again with bends as wide as the game's banked ones, for 324 places. All but 13 of 2,060 doors still got a line, a 45 degree plunge fitted in every place I tried, and three lanes across a wide door worked. What does not survive is the number of choices: real switches need 20 m of flat, gentle track, and that halves them, to about one split for every 860 m of track instead of 430 m. The one thing that must change: the first shift has to lay the straights for the switches on purpose, as it does its plunge or its lap, not leave the second shift to look for them. The rock, the timber and the triangle count have still only been tried in the crude test world, so they are the next risk.

## [serious] With real switches the choices drop by half
wrong: On a three-minute ride the user meets about half as many choices as in the test world behind the pictures. That is roughly one every 45 s instead of one every 22 s, against the 390 m they called fine. The design's own 'two or three links a place' is this lower number, but the design does not say so.
evidence: Measured, 96 places, one seed, 250 m down. The test world as it stands: 8.0 links a place, one split for every 427 m of track. With the game's switch lead (20 m flat, 64 m radius, looked up in link.rs lines 67-68 and 310-321) and straight track under both ends: 1.4 links with the same search, 2.7 when only fitting spots are tried. That is one split for every 863 m, and 856 m over 324 places. Only 23 % of the track is straight enough ahead for a switch. Making every way point a straight of 48 to 75 m helped only a little: 3.7 links, one split for every 757 m. This counts splits per metre of track laid; a rider on the through lines meets them somewhat oftener.
way out: Make a 'switch seat' a thing the first shift lays: 45 m of flat, straight or very gentle track, two or three on each through line. Set them in pairs, a seat on one line and a seat 5 to 25 m lower on another within reach, then lay the link between the two. Count the lane changes of the wide road as choices too. Check for one split in 450 m or less before any rock is dug, because everything later is built on these lines.

## [serious] The 24 second place is two doors that run into each other, and some doors lead nowhere
wrong: The solver repeats a hopeless place twelve times and still gives up. With real bends a few lines that come in through a door find no way on. The rider would be on a line that ends ahead of them with no choice before it, which the requirements forbid.
evidence: Measured: I ran the design's worst place, (1,1,6), again. It took 24.9 s and left two doors in its floor unserved, because their first 30 m cross each other. The design's other failing place, (4,2,0), also has a door that runs into another door. With real bends and at most three rounds, 324 places: median 0.74 s, 99 in 100 under 5.1 s, worst 6.7 s. Unserved: 4 of 1,031 doors in and 9 of 1,029 doors out, mostly doors in a floor or ceiling with no room behind them. Reckoned: about 1 three-minute ride in 40 would meet a dead end.
way out: Test a door against the other possible doors of both its places when it is drawn, and let it give way to any with a lower draw, whether or not that one stands. That needs only a fixed distance. Ask for 5 m of room 30 m inside, on both sides. Stop after three rounds. Lay the lines in first. A door out that gets no line is simply where a line begins underground, which the user called probably fine. For a line in, the last resort is to lay that place again with that door first.

## [serious] One place alone is over the triangle budget, so 'either or' is not a choice
wrong: The game slows down or breaks its own budget in every big space. It builds and draws all rock within reach, also behind solid rock.
evidence: Reckoned from the test: 45,000 m2 a place at 14 triangles is 630,000, against 500,000 alive at once (looked up, terrain.rs line 104). The only limit in drawing besides the camera's angle is 210 m (terrain.rs line 175). Read from the test's logs: rock in sight in 72 pictures, middling 800 m2, most 11,055 m2, or 264,000 triangles with track and timber. Everything ahead to 180 m, hidden or not, in 24 pictures: middling 36,000 m2 (505,000 triangles), most 100,500 m2 (1.4 million).
way out: Choose the list of rock blocks that can be seen from each 10 m of rail, and build only those. triangles_in_sight in camera.rs already sends the looks and then throws the list away. Leave out the idea of coarser rock past 60 m: I found nothing in mesh.rs that joins two cell sizes, and it would still leave up to about 400,000 triangles of rock alone (reckoned).

## [serious] Lines must be searched with real bend shapes, not dressed afterwards
wrong: If the search uses plain arcs and swaps in real pieces at the end, wide turns swing out several metres. A line then runs through a neighbour it had cleared on paper.
evidence: Measured: I re-laid the found lines in the game's own Straight, Bend and Fork pieces. They end 3 to 8 cm from their door (middling; worst 35 cm) and within 0.05 degrees of its heading, before any final correction, and link.rs lines 637-662 closes such a gap to 5 mm. So ending in the door is not the problem. But the worst point of a line strays 4.5 to 5 m from the rough way (middling), the clear space kept is only 4.4 m, and 13 to 16 in 100 lines could not be re-laid at all.
way out: Work out a table of real bend shapes once, by angle and radius, and let the search draw from it. The last leg into the door is then closed by the link solver that exists. Changes of slope inside a line need 10 to 15 m of easing each (reckoned; the test world changes slope from one 2.5 m point to the next).

## [serious] The rock and the supports have not met the game's own code
wrong: The design says 63 % of the track lies on the ground and the chooser does the rest. The first real picture may show far more timber, or track that nothing holds.
evidence: Looked up: the test counts rock up to 4.2 m under the rails as ground (v2/dig.rs line 169), the game only 1.8 m (choose.rs line 40). The '45 m of 354 km held by nothing' comes from an older program at 400 m down; the world in the pictures has 1,892 m of 1,174 km under a stricter bridge rule (v2/list24.log). The digging in 4 m lumps is in no game file, and grown.rs cannot make a space round several lines.
way out: Give the dug rock the two questions the chooser asks (the trait Rock in supports.rs: where a look meets rock, and whether a point is rock) and run choose::along over ten places before drawing anything. Put a sill of rock under the rails at every door that opens through an arch, so that no support has to be decided across two places.

## [minor] A door must also agree on steepness and speed
wrong: A line that has just plunged comes through the next door much faster than the others, into bends the next place laid for the usual speed.
evidence: Reckoned with the design's plunge.py: 24 to 26 m/s at the foot and still 22 to 24 m/s 100 m on, where 17.6 to 19.2 is usual. The design's door holds a spot, a heading and a height only. link.rs already takes the steepness at each end from the depth.
way out: Add to the door the steepness of its depth and a lowest and highest speed. Keep a plunge at least 200 m of track before the door out.

## [minor] The wide road: about half its lanes borrow another line, and the upper place is slow
wrong: Two lanes can lead to the same place, so changing lane sometimes changes nothing.
evidence: Measured with real bends, 8 roads: all 48 lane ends got a line, but only 24 run from door to door; the rest split off or join a line in the same place. On bare bends, 12 roads: 41 of 72. The upper place takes 6.6 s (middling), at worst 14.6 s with real bends and 23 s bare.
way out: Do not let two lanes of one road join each other's lines, and see to it that they reach at least two different doors. Work out places with a road first, two places ahead of the cart.

## [minor] More lines deeper needs more doors deeper
wrong: 'Three through lines near the top, up to five deep down' cannot happen with about 3.2 doors each way in every place: a place has as many through lines as it has pairs of doors.
evidence: Measured: 2.6 to 2.7 through lines a place at 3.2 doors in and 3.2 out. The rest is reasoned.
way out: Let the number of doors out grow with depth, with the extra lines beginning underground, and measure the time and the triangles again at that number.

# protect
- Doors that both places work out alone from the seed. If one place comes out differently, the change stays inside that place. Every line of the design hangs on this.
- Real bend sizes cost almost nothing in the big spaces: 42 % of the through lines lie where the big space will be dug, against 44 % with bare bends (measured, 96 places).
- The plunge as the first line's own moment, laid before anyone else. A fall of 26 m in 47 m seen from above, with a 20 m run-up, went into the first line of 96 of 96 places, in the big space in 69 of them, and cost no door (measured). The game's Drop piece needs a steeper limit and a longer lip than foot; today it tips at most 26 degrees and both ends are alike (planner.rs line 3255, piece.rs).
- The wide door. A straight road of 290 m has room at 84 % of the walls that have room for a road at all, and every one of the 96 places had a lower neighbour that takes one (measured). With real bends 1 of 139 other doors was lost. Which pair of places gets a road can be known by the lowest draw among the pairs either place could make: a fixed distance (reasoned).
- The rock last, and the crew's habit shaping it.

# ask the user
- For the first kilometre you ride: is it fine if the route is fixed and the switches are drawn but do nothing yet? (I would say yes. It puts the caves under you sooner; working switches come in the next build.)
- On the wide road, must all three lanes lead to different places, or is two enough? (I would say at least two always, and three where the places have the doors for it.)
- A cart leaves a steep plunge about 5 m/s faster than usual. Should easy track follow until it has slowed, or may it race into the next place? (I would say about 200 m of easy bends, still fast, then the usual speed.)

# show first
First the lanes on the test yard: they need no world, they are the part the user asked for by name, and every wide door depends on the ridden length of that change of lane. Then one kilometre on real pieces that goes through one door, from one big space through a drift or small cave into the next. That is what shows whether the ride only goes big, small, big, small. Show one kilometre picked and one taken blindly, and say which is which.

Order of work to that kilometre:
1. Places, doors (with heading, height, steepness, speed and the clash rule) and through lines in minecart_gen, searched on a table of real bend shapes. Tests: the same place from two windows, every line in has a way on, nothing nearer than the clear space.
2. Switch seats and links. Do not go on until there is a split for every 450 m of track or less.
3. The plunge or lap for each place's first line, and the wide road laid from the pair's own draw.
4. The dug rock as a field the game's mesher and support chooser can read. Run the chooser over ten places and look at pictures from the cart.
5. Bake the kilometre: route, other lines, timber, and only the rock blocks seen from the route, saved to a file.
6. In the game, a flag beside --yard that loads the file: a fixed route fed the way RepeatingSource (track/source.rs) does it, with the live terrain off.
7. After the user has ridden it: switches that work, by unrolling the net two choices ahead into the game's tree of track, and joining rails drawn.

What could sink it, in this order: step 2 not reaching enough choices; the dug rock looking like lumps or sleeves in the game's own mesher; far more timber than the test shows.

# not checked
All my runs used one seed, 250 m down, and mostly 96 places (324 for the unserved doors and the times). I laid real pieces from above only; slope changes inside a line are reckoned. I did not dig rock round the real lines, run the game's support chooser, count how many other lines are in sight with fewer links, or lay the crossovers, closings, jumps, level crossings or obstacles. I counted splits per metre of track, not choices per ride. I did not start the game. My programs and logs are in (temporary folder, gone) critics2/builder/ (real*.rs, wide*.rs, runs.log, runs2.log, runs3.log); the wide road with real bends, the re-run of place (1,1,6) and the run with straights at every way point were printed to the screen only.
