# STL Editor: user guide

CAD-style editing for STL, 3MF and OBJ meshes: sketch on a face and extrude or cut, drill
holes, add or subtract shapes, split, mirror, hollow, scale, repair and simplify. Everything
goes into an editable history (the timeline), so you can change an earlier step later.

## Start

**STL Editor 2.0** is one file per system, from the
[website](https://natterman12.github.io/STL-Editor/) or the
[release page](https://github.com/natterman12/STL-Editor/releases). Nothing is installed.

- **Windows:** download **STL-Editor-2-Windows.exe**, put it anywhere and double-click it. It
  isn't code-signed yet, so Windows may say "Windows protected your PC": click
  **More info › Run anyway**.
- **Mac and Linux:** see *Linux and Mac (beta)* below.
- **In your browser:** open https://natterman12.github.io/STL-Editor/app/ in Chrome, Edge,
  Firefox or Safari. See *Web edition* below for what's different.
- Drag files onto the window to insert them, or use **Open mesh…** on the start page.
- If something goes wrong, the log is in `%LOCALAPPDATA%\STL Editor 2\log.txt`.

**STL Editor 1.x** still works, and its downloads stay on the
[release page](https://github.com/natterman12/STL-Editor/releases) (the newest is 1.17.1):

- Portable version: double-click **STL Editor.exe** in the unzipped folder.
- Installed from source with `install.ps1`: double-click **STL Editor** on the Desktop (or the Start Menu).
- Right-click any `.stl`, `.3mf` or `.obj` file → **Edit in STL Editor** (after `install.ps1`).
- `STL Editor (debug).bat` starts it with a console window if something goes wrong.
  The log is in `%LOCALAPPDATA%\STL Editor\log.txt`.
- Web edition: the 1.x one has moved to https://natterman12.github.io/STL-Editor/app1/ (the
  old address now opens 2.0). Work it autosaved in your browser is still there.

1.x and 2.0 can sit side by side: neither replaces the other, and 1.x does not update itself
to 2.0.

## What's different in 2.0

STL Editor 2.0 is the same editor rebuilt from the ground up. The tools, the timeline and
`.stlx` projects work as described in the rest of this guide, except for what is listed here.
Things marked **(2.0)** further down are only in 2.0.

**Your projects.** A project made in 1.x opens in 2.0 and rebuilds the same. Going the other
way is not promised: a project that uses something new in 2.0 (a dovetail, a screw head pocket,
a hole tied to an edge) may not rebuild the same in 1.x. 2.0 keeps its own settings, recent
files and autosave copies, so it does not pick up the ones from 1.x, and the two can be
installed side by side.

**Moving the view.** 2.0 uses the mouse the way Fusion does:

| Action | How (2.0) |
|---|---|
| Orbit | Right-drag, or Shift + middle-drag |
| Pan | Middle-drag |
| Zoom | Wheel (zooms toward the part under the cursor) |
| Trackpad | Two-finger scroll pans; with Shift it orbits |

The left button never moves the view, so a stray drag can't spin the part while you pick. On a
touch screen one finger still orbits. *View › Orbit Around* chooses what the view turns
around: *View Centre* (the start), *Origin* or *Under the Cursor*. After Sketch or Look At,
orbiting turns around the middle of your parts.

**While you work**

- **Cancel a long job.** The "working" note has a **Cancel** button. It stops the rebuild and
  leaves the project exactly as it was. Opening a project can't be cancelled.
- **You can keep clicking** in the Browser and on the timeline while a rebuild runs.
- **Drag the timeline marker** to roll back to an earlier step, or forward again.
- **Cuts show in red.** While a tool that removes material is open, the shape it will cut away
  is tinted see-through red. *View › Tint Cuts in Previews* turns that off.
- **Clicked points are small dots** that stay the same size on screen, so they don't cover the
  spot when you zoom in.
- **Planes show when you need one.** While a tool waits for you to pick a plane, the three
  origin planes appear, and go away again afterwards. They reach a little past your part on
  every side, so there is always some plane to click next to it.
- **More options.** Tool panels put the settings you use most at the top; the rest are folded
  under *More options*.

**Tools**

- **Hole and Thread: place from an edge.** Under the point, **Pick edge** lets you click a
  straight edge of the part or a sketch line and type how far the hole is from it. Pick two
  edges to fix the spot exactly. If the part changes size later, the hole keeps its distances.
- **Hole and Thread: move a placed point.** Press its dot and drag it along the face. For a
  Hole you can also click the dot (it turns amber) and then click where it should go. Esc lets
  go of it. Distances from edges stay and show their new values.
- **Thread: Screw head.** For a tapped hole, choose *Flush* (no pocket), *Socket head cap*
  (a flat-bottomed pocket) or *Countersunk* (a cone). The pocket is cut for the head and the
  thread starts at its bottom, so *Length* is still all thread. Picking a screw size fills in
  the head sizes; change them if your screws differ.
- **Split: Distance.** After you pick the split plane, drag the arrow or type *Distance* to
  slide the cut through the part. See also *Split connectors* below.
- **Move** snaps to the grid and to the plate; hold Shift to move freely. *Drop to bed* is now
  **Drop to plate**, and it sets a turned part down on its lowest point.
- **Shell and Hollow** make square inside corners and a wall of exactly the thickness you set.
  In 1.x the inside corners were slightly bevelled.
- **Measure** also shows how far apart the two points are along X, Y and Z, as dotted lines
  with their lengths.
- **Bodies in a tool:** once the picks above it are filled, a *Bodies* box takes clicks, on
  the part or on its row in the Browser.
- **Snap-fit is gone** from the toolbar and the tool search. A Snap-fit step in an older
  project still rebuilds, and you can still open it from the timeline.

**Section view**

- Besides X, Y and Z you can click any flat face or plane to cut along it.
- A **Distance** box and a drag arrow replace the slider. The box takes inches and
  expressions like `=height/2`.
- The cut face is drawn in the part's own colour, a little darker, with diagonal **Hatch**
  lines (untick *Hatch* for a plain face). Nothing behind the cut shows through it.

**Sketching**

- **Sizes go in boxes beside the shape** as you draw. Type a number and the other sizes keep
  following the pointer. A typed line angle is kept as an angle dimension.
- **Colours:** the shape you are drawing is green, and closed shapes are filled pale blue.
  In the dark theme, shapes that can still move are blue, fully defined ones are near-white
  and the selected shape is amber. In the light theme, shapes that can still move are
  near-black, fully defined ones are dark blue and the selected shape is bright blue. Red
  still means relations that can't all be met.
- **Snaps** show a small marker with a word saying what was found, and a line can snap
  tangent to a circle or arc. Grid snap starts on *Auto*, which follows the grid you see at
  the current zoom.
- **Line up with another sketch.** While you draw, the ends, midpoints and centres of your
  other sketches show as small dots, even when those sketches are on a different plane. Move
  the pointer level with one (or straight above or below it) and a dotted guide line appears;
  click and the new point is tied to it, so it follows when you change the other sketch. Click
  right on a dot to join to it. Hide a sketch in the Model Tree if you don't want its dots.
- **Only the sketch's own grid shows** while a sketch is open; the bed grid is hidden.
- **A sketch on a face follows the part.** If you later Move, Rotate or Mirror that body, the
  sketch goes with it.
- **Text fonts:** the list starts with the built-in fonts and any you added. *More: fonts on
  this computer…* adds the fonts installed on your computer. Font files must be `.ttf` or `.otf`.

**Supports**

- **Fins kept as a separate body follow their part.** Move the part and its fins move too.
  Split it and each fin goes with the half it stands under.
- **Fins are rebuilt after you change the part.** When you Move, Scale, Lay Flat or Split a
  part that has Support Fins, the Support Fins step is run again last, on the part as it is
  now. Walls you drew by hand in that step are taken out, and a note tells you, so draw them
  again afterwards. Draw Walls steps are carried along instead.

**Output**

- **Send to Slicer** sends a 3MF (1.x sent an STL), and the menu lists only the slicers found
  on your computer.
- **Export › STEP** is in the desktop app too, not just the web edition. It writes flat
  faces, as described under *Output* below.

**Saving and updates**

- **Recover Unsaved Work** has **Discard all**, which asks once and then removes every copy.
- **Help › Update Settings** is one switch: *Check for new versions once a day*.
- **Help › About STL Editor** has a *Third-party licences* link. It opens a page in your
  browser with the licence of every open-source project 2.0 is built from. The page is
  inside the app, so it opens with no connection.
- **Update now** works on Windows wherever you keep the app (the Downloads folder, the
  desktop, a USB stick): it downloads the new version and puts it in place of the one you
  have, under the same name, so your shortcuts keep working. Close other STL Editor 2.0
  windows first. A copy in a folder Windows won't let it change gets a *Download* button.
- **If the graphics driver restarts,** 2.0 saves your work, tells you, and starts again with
  your work open.
- **If the engine stops unexpectedly,** a **Restart** button reopens the last project you
  opened or saved.
- The log is in `%LOCALAPPDATA%\STL Editor 2\log.txt`.

**Web edition**

- **Saving, Recent, offline and installing** work as described under *Web edition* below,
  with these differences:
- **Export** asks where to put the file in Chrome and Edge, and downloads it in other browsers.
- *File › Recent* reopens files you opened or saved in place (Chrome and Edge; the browser may
  ask for permission again). In Firefox and Safari it lasts until you close the tab.
- **Installing:** use the install icon in the browser's address bar. There is no
  *Help › Install STL Editor* item. The installed app is called *STL Editor*.
- **A new version:** a small bar at the bottom offers *Reload now*. Save your project first.
- Cancel can stop a job that is already running in a recent browser (Chrome or Edge 137,
  Firefox 153, Safari 27, or newer). In older ones the job finishes first.

## Linux and Mac (beta)

The Mac and Linux builds are betas: they work like the Windows version, but they are newer and
less tested. If something goes wrong, the web edition is the safe choice.

### 2.0

Both downloads are on the [release page](https://github.com/natterman12/STL-Editor/releases).
Nothing is installed.

**Mac** (Apple Silicon: M1 or newer):

1. Download **STL-Editor-2-macOS.app.zip** and unzip it.
2. Move **STL Editor 2** to your Applications folder if you like.
3. The app isn't signed by Apple, so the first time, right-click it and choose **Open**. If
   macOS still blocks it, open **System Settings › Privacy & Security** and click
   **Open Anyway**.

Intel Macs should use the web edition.

**Linux** (64-bit Intel or AMD):

1. Download **STL-Editor-2-x86_64.AppImage**.
2. Make it executable: right-click it, **Properties › Permissions**, and tick *Allow running
   as a program* (or `chmod +x STL-Editor-2-x86_64.AppImage` in a terminal).
3. Double-click it.

When there is a new version, the app tells you and offers a **Download** button. *Update now*
is for Windows.

**Send to Slicer** finds Bambu Studio, OrcaSlicer and PrusaSlicer. On a Mac the slicer must be
in the Applications folder. On Linux it must be installed as a normal program or as a Flatpak;
a slicer that is only an AppImage file is not found, so export a 3MF and open it there.
**To STEP** is Windows only.

### 1.x

**Linux:**

1. Download the Linux `.tar.gz` from the release page and extract (unzip) it.
2. Open the folder and run the **STL Editor** program inside it.

Linux needs no install.

**Mac:** there is no 1.x Mac download. Use 2.0 or the web edition, or build 1.x yourself.

To build it, you need an Apple Silicon Mac, macOS 13 or newer, and Python 3.12 (from python.org
or Homebrew). Open Terminal, go to the folder with the source code, then run:

    python3 -m venv .venv
    source .venv/bin/activate
    python -m pip install -r requirements.txt "pyinstaller>=6.10,<7" PyQt6 PyQt6-WebEngine
    python packaging/build_native.py --target mac-arm64

The zip appears in the **dist** folder as **STL-Editor-macOS-arm64.zip**. Unzip it and move
**STL Editor.app** to your Applications folder. The app isn't signed by Apple, so macOS blocks it
the first time: open **System Settings › Privacy & Security** and click **Open Anyway**.
To run without building, from the same folder: python3 main.py (after the install step).

**Send to Slicer** on Mac and Linux finds Bambu Studio, OrcaSlicer and PrusaSlicer.
**To STEP** is Windows only.

## Mouse

| Action | How |
|---|---|
| Orbit | Left-drag |
| Pan | Right-drag or middle-drag |
| Zoom | Wheel (zooms toward the cursor) |
| Select a body | Click (Shift-click adds) |
| Sketch on a flat face | Double-click the face |
| Body menu | Right-click a body |

In a sketch, the left button draws; orbit with right-drag and pan with middle-drag.

2.0 uses different buttons (right-drag orbits, middle-drag pans): see *What's different in 2.0*.

## Typical workflow: cut a pocket into an STL

1. Open the STL (File › Open or drag it in).
2. Double-click the flat face you want to work on. You're now sketching on it.
3. Pick **Rectangle**, **Circle**, **Slot** etc. Click to draw. To get exact sizes, type
   numbers while drawing (Tab for the next value, Enter to place). Shapes inside shapes
   become holes in the profile.
4. Click **Finish & Extrude**, choose **Cut**, set the depth, and press **OK**.
   Cuts automatically go into the material.

Double-click any item on the timeline to change it later; the steps after it update.

## Tools

The toolbar has four tabs, and each tool is on one of them only:

- **Model**: Create (Sketch, Extrude, Revolve, Loft, Sweep, Primitive), Modify (Push/Pull, Combine, Split,
  Mirror, Pattern), Holes (Hole, Thread, Resize Hole), Shape (Hollow, Shell, Offset Body) and
  Reference (Plane, Parameters).
- **Print**: Position (Lay Flat, Move, Rotate, Scale), Fit (Fit to Bed, Plate Layout, Fit Test), Check (Thin-wall Check) and Output (Export,
  Send to Slicer).
- **Supports**: Support Fins and Draw Walls.
- **Mesh**: Repair, Simplify, Remesh, Separate, Remove Bodies, Sculpt and To STEP.

**Inspect** (Measure, Section, Properties) sits at the right end of every tab. Buttons with a
▾ open a short list (Primitive, Plane, Rectangle), and a group name with a ⌄ under it lists
that group's tools. Press `Ctrl+K` or `/` (or click the search box at the top right) and type
to find any tool by name. In a narrow window the toolbar shrinks to icons, and anything that
still doesn't fit goes under **»**.

The model fills the whole window. The **Browser** (called the **Model Tree** in 2.0: your
bodies, sketches, parameters and, in 2.0, every feature such as an extrude or a sweep)
floats at the top left, a tool's settings open in a panel at the top right, and the
**History** bar along the bottom holds the timeline. The view buttons (Top, Front, Iso, Fit…)
sit at the top of the model.

**(2.0)** With nothing open, the start page offers **Open mesh�**, **Start with a box** and
**Start blank** (an empty workspace, ready for a sketch).

**(2.0)** In the Model Tree, click the small arrow in front of *Bodies*, *Sketches*, *Features* and the
other headings to fold that list shut or open it again. Click the pin at the top right of the
panel to unpin it: it then shrinks to its title and comes out when you point at it. Click the pin
again to keep it open. The app remembers the pin.

**(2.0)** Click a sketch, plane or feature in the Model Tree, or a step in the History bar, to select it:
its row is highlighted and a sketch lights up in the view. Press `Delete` to delete it (`Ctrl+Z`
brings it back), or right-click it for **Edit**, **Hide / Show** and **Delete**. `Esc` lets go
of it. A body works the same way: click to select, right-click for its menu, and `Delete` opens
Remove Bodies with it picked.

Tool panels keep the everyday settings at the top. Sections with a › fold away the rest:
click the heading to open or close it, and the panel remembers that next time. A closed
section shows "2 changed" when you've changed something inside it.

**Create**: Sketch, Extrude (new / join / cut / intersect; one side, flipped, symmetric or
two sides; through all; taper), Revolve, Loft, Sweep, Box, Cylinder, Sphere, Cone, Torus (click a face
to place them on it).

**Loft**: joins two or more sketches into one solid, like a bottle or a transition piece.
Draw each shape as one closed outline (no holes), each on a plane parallel to the others, and
pick them in order from one end to the other, each one at a new height. The shapes don't have
to match: the outline is blended from one to the next. **Sweep**: drags one closed sketch along
one sketch path, like a tube or a rail. The path is one open chain of lines and arcs that
doesn't cross itself. The profile starts at the path's first point and turns to face along the
path, so draw it around the path's start. Sharp bends are mitred, so the corners stay square.
Version 1 limits: no holes in the profiles, no guide curves, no closed paths (a ring or a loop).

**Modify**: Resize Hole (click the wall of any round hole or pin, even in a downloaded STL: it's measured, then type a new diameter, pick a common size like *M3 heat-set insert* or *6 mm magnet*, or fill the hole. **(2.0)** Click several holes to change them in one step, and click one again to take it off the list. Tick **All of this size** to add every other hole on the part that measures the same as one you clicked. Set **Change** to **Tolerance +/-** to change every picked hole by the same amount, whatever its size: a plus number makes the holes bigger, a minus number smaller. +0.2 mm is a common fix when holes print too tight. A hole that follows a curve, like one cut with Sweep, works the same way, also when it meets a face at a slant: click its wall), Offset Body (grow or shrink a whole part by a set distance, e.g. 0.2 mm for a tighter or looser fit), Hole (simple, counterbore, countersink, nut trap; click several points; presets for
heat-set inserts (M1.6–M5 and #2-56–1/4"-20), screw clearance (M1.6–M8 and #2–3/8"),
socket-head counterbores, hex nut traps, holes for self-tapping screws (M1.6–M5) and magnet
pockets, metric and inch, with a print tolerance), Push/Pull (drag a flat face out or in), Combine (join /
cut / intersect bodies; Cut takes a *Clearance* that grows the cutting bodies first, so a part made to fit the cut-out isn't too tight), Split (by a plane or flat face),
Move / Rotate and Scale (drag the arrows, rings or handles on the part and the change is
applied as soon as you let go, or type the numbers and press OK; a rotated part lands on the bed instead of hanging through it, and Move Z then lifts
it off; also "drop to bed" and "centre on origin"; Scale by factor, to size, or unit
conversion), Pattern (linear or circular, of bodies or of features), Mirror (bodies or
features). Split can add connectors at the cut.

**Split connectors** (2.0):
- *Connectors* adds pins, holes with loose pins, filament pins, magnet pockets or a
  *Dovetail*. A dovetail is a tongue on one half and a matching groove in the other. It runs
  out to the edge of the cut, so you slide the halves together from the side and they can't
  pull apart. *Dovetail width* is how wide it is at the cut face; it gets wider towards its tip.
  *Slide* picks whether it runs along the long side of the cut (grips more) or the short side
  (a shorter slide). Print each half lying on its cut face and the dovetail needs no supports.
- *Placement*: *Auto* spreads the connectors over the cut face; set *How many* to ask for a
  number on each piece of the cut (0 lets the app choose). *Centre* puts one in the middle of
  each piece. *Place by hand* opens the view at the cut so you can see the face: click where
  you want each connector. Each spot shows how far it is from the left and bottom edges of the
  cut face; type a new number to move it. A spot too close to the edge gets a warning.
- *Each piece its own body*: when the cut goes through several separate parts of the model
  (two legs, say), each one becomes its own body. It's on for new Splits.

**Shape**: Hollow, Shell, Lattice and Offset Body.

- **Hollow** makes the part a closed shell with walls of the thickness you set. Use it to
  save filament or resin, then add a hole to let resin drain.
- **Shell** does the same but leaves faces open, like turning a block into a box or a cup.
  Set *Open faces* (up to 4) and click each flat face to remove. *Wall* is measured inward,
  so the outside size stays the same. *Quality* works like Hollow's. With no open faces you
  get a closed hollow, the same as Hollow. Use Shell when you want to reach inside the part.
- **Lattice** hollows the part like Hollow, then fills the inside with a grid of thin round
  struts, so it saves plastic but stays stiffer than an empty shell. *Wall* is the solid skin
  kept around the outside. *Cell size* is the gap between struts (the grid is spread evenly,
  so the real gap can differ a little). *Strut width* is how thick each strut is; it must be
  smaller than the cell. Bigger cells and thinner struts use less plastic. Small cells make
  many struts and take longer. *Quality* works like Hollow's. The grid is a plain square
  grid; other patterns are not available yet.
- **Offset Body** grows or shrinks the whole part by a set distance.

**Threads**: Thread tool: tapped holes or screws/studs, ISO metric M1.6–M30, UNC #1-64 to
3/4"-10 and the common UNF sizes (#0-80, #10-32, 1/4"-28…) or any
size, right or left hand, chamfered ends and a print clearance (0.2–0.4 mm works well on
FDM; pitches of 1 mm and up print most reliably). **(2.0)** *Screw head* adds a pocket for a
socket head cap or countersunk screw above a tapped hole, and a placed point can be dragged or
set from an edge: see *What's different in 2.0*.

**Print**: Lay Flat (click the face to put on the bed, or let it pick the most stable side).
Fit to Bed: pick your printer and big parts are cut into pieces that fit, with
connectors at every seam. Connector types: printed pins, holes plus loose printed pins,
holes for 1.75 mm filament (good for thin shells like helmets), 6×3 magnet pockets, a
dovetail (2.0), or none. *How many* (2.0) sets the number on each seam.
"Smart cut positions" moves each seam to where the part is thinnest.

**Fit Test** (Print tab): shows which clearance your printer needs. It makes two parts: a plate
with a row of holes, each a little wider than the last, and one loose peg with a six-sided grip.
The clearance of each hole is cut into the plate in front of it (0.05, 0.10, ...). Set the peg
diameter, the first clearance, the step and how many holes (for example start 0.05 mm, step
0.05 mm, count 6 → 0.05 to 0.30 mm), plus the plate thickness and the gap between holes. Print
both as they are laid out, try the peg in each hole, and read the number beside the loosest
hole that is still snug: use that clearance when you design press-fits. (1.x made the pegs
part of the plate and had no numbers.)

**Thin-wall Check** (Print tab): finds walls, pins and ribs that are thinner than a minimum you
set, because they may not print. Pick the body and type the "Minimum thickness" in mm (0.8 mm is
a good start for a 0.4 mm nozzle; use two nozzle widths if you want it strong). The result shows
below the panel: how many thin spots there are, the thinnest width, and roughly where they are
(X, Y, Z of the part). It only reports; it never changes the part. The size is a close estimate,
and a very small thin bit on a very large part can be missed. To fix a spot, thicken it with
Push/Pull or Offset Body.

**Plate Layout**: tick the bodies you want on the bed and it sets them side by side, each one
sitting on the bed, with the whole group centred. Pick your printer (or a custom bed size) and
the gap between parts in mm (5 mm is a good start; use more if the parts are big and you want
room to pull them off the plate). Turn on "Allow turning 90°" to let a long, thin part lie
the other way when that makes it fit. The layout is the same every time for the same parts. It
only lays out the bodies you tick: it doesn't check them against other parts on the bed. Nudge
anything afterwards with Move. If a part is too big for the bed or the rest won't fit, you get
a message saying which part, and nothing is moved. Try a smaller gap, turning, a bigger printer,
or Fit to Bed for parts that are too big.

**Support Fins** (Supports tab, built from [Support Fins](https://github.com/gittrahan/support-fins)
by gittrahan): printing a part tipped on an edge is often much stronger than printing it flat,
but it needs supports. Support Fins adds breakaway fins (thin walls with one-layer *tines*
that grip the part and snap off) and a bed pad, as part of the mesh, so it prints the same in
any slicer with supports turned off.

1. Click **Support Fins**. Faces that need support turn red straight away (amber ones are
   small enough to bridge), and the green fins appear next to the part a moment later with a
   one-line summary (walls, tines, anything it couldn't reach).
2. **Rotate** (the panel starts here): drag the rings on the part to turn it the way you want
   to print it. It stays on the bed, the turn is applied as soon as you let go (one *Rotate*
   step on the timeline), and the fins are rebuilt. You choose the orientation; Support Fins
   only suggests: **Suggest orientations** (in the Print check section at the bottom of the
   panel) tries the part every way down and lists the best
   few (how much needs support, how tall, how many fins, how much plastic), and *Use* turns
   the part that way.
   **Strength** says how the layers sit for this pose: prints are weakest across their
   layers, so a long part standing up is the weak way to print it. Set *Load in use* (how
   the part is pulled when it's used) and it says whether the load runs along the layers or
   across them, with *Turn it to the strongest pose* when a better one exists.
3. **Add fins**: draw walls by hand where the auto fins left a gap (line, multi-line, curve,
   gusset, anchor or drop fin, as in Draw Walls below). **Fill gaps** (under the red spots
   readout) puts a wall across every bare spot at once; **Drop fin** lets you click one red spot
   to fill just that one. **Remove fins**: click a fin to take it away (it turns see-through
   red); click it again to bring it back, or *Bring all back*.
4. Adjust the settings and press OK. **Add as**, right under the part's name, decides how the
   fins are added: *Part of the body* joins them to the part so it exports as one object;
   *Separate body* keeps them apart so you can hide them. The panel opens with Placement and
   Setup showing; the rest (Tines, Clearances, Sway braces, Walls) fold away until you need
   them.
   **Print check**, at the bottom, sums it up in two cards: **Held** (how much of the
   overhang the fins hold, see below) and **Support plastic** (what the supports add, in
   grams, from their exact volume). Under them are Suggest orientations and Strength (in
   Rotate), *Material* (your filament for the plastic estimate: PLA, PETG, ABS, ASA, TPU or
   Nylon) and *Bare beyond*.
   A moment after the fins appear, the check under the cards looks at them once more. When some
   overhangs are too shallow for a fin the way the part sits, it names a turn that leaves fewer
   (for example *Laying it on its right side leaves none of them*), and **Turn it that way** does
   it. When a support is thinner than one line of your nozzle, or starts in mid-air, it says how
   many such spots there are; **Show** outlines each one in orange (*Previous* / *Next* to step
   through them). Look at those spots in your slicer's preview before printing. Fins you removed
   or drew by hand aren't part of the check.

The settings are Support Fins' own: Auto or Full coverage placement, overhang angle, nozzle,
tines (grip, horizontal for FDM or vertical pins for resin, layer height), support gap, bed
pad, line anchors, sway braces for tall parts, cutouts, wide-face coverage and plate-only. Hover
the **?** for each one. Auto lays long thin fins about 9 mm apart that follow each overhang;
Wide-face coverage sets how far apart they are (left for fewer fins, right for more support).

Supports stay editable. Clicking **Support Fins** (or **Draw Walls**) again on a part that
already has them opens the same step to change it, rather than stacking a second set on top.
Double-clicking the step on the timeline does the same. If you move, turn, scale or lay flat
a part after its fins were added, the move goes in before the fins on the timeline, so the
fins are rebuilt for the new position instead of tipping over with the part. Walls you drew
by hand stay where you drew them, so check those afterwards. **(2.0)** This works differently:
the Support Fins step is run again after the change, and hand-drawn walls in it are taken
out. See *What's different in 2.0*.

**Draw Walls** is Support Fins' Draw mode: the red faces show where support is needed, and
you place breakaway walls under them by hand, as many as you like:

- *Line*: click the two ends of a wall; keep clicking pairs to add more.
- *Multi-line*: click each corner of a wall that changes direction; double-click the last
  point (or press Enter, or *Finish wall*) to end it.
- *Curve*: click the two ends, then a point on the curve between them.
- *Gusset*: a fin that stands off a side of the part instead of the bed, like the triangle
  under a shelf. Click the side (low enough for the fin to climb out at 50°), then the
  overhang it should reach.
- *Anchor*: a rib that holds a tall side, or a back that leans up, from the bed. Click the
  side where it should stand.

A green band follows the pointer while you draw. Esc drops the wall in progress, Ctrl+Z (or
*Undo*) takes back the last point or wall. A wall Support Fins can't build is drawn red with
the reason. Both tools are timeline steps you can edit later.

New Support Fins releases are picked up automatically: the web edition gets them when the
site updates, and the desktop app downloads the new engine in the background and uses it
from the next start (if update checks are on). Settings a new release adds show up in the
panel by themselves, and settings you haven't changed follow the new defaults. Help › About
Support Fins shows the version in use.

- **Held**: once the fins are built, the overhangs they hold turn pale and any left bare stay
  bright red. A bare spot is overhang further than *Bare beyond* (5 mm to start with) from
  the top of a fin or from a wall of the part it grows out of. The Held card says how much of
  the overhang is held and how many bare spots there are; the line under it says how far the
  worst is from a support. *Bare beyond* is in the Print check section.
  To fix them, switch Placement mode to Full coverage, raise Wide-face coverage, or draw fins
  there in *Add fins*; the check runs again each time. Bridging a few millimetres usually
  prints; much more than 5 mm sags, so lower *Bare beyond* for a stricter check.

**Planes** (Model tab › Plane): Offset Plane, Plane at Angle, 3-Point Plane, Midplane. Any
flat face also works as a plane.

**Sketch tools**: Line (connected segments), 3-Point Arc, Rectangle, Centre Rectangle,
Circle, Polygon, Slot, Text, Project, Use Edge, Import SVG / DXF, Trim, Offset, Mirror (across a sketch line), Round corner (rounds a polyline corner with a 2 mm arc), Construction.

- **Text**: click where it should start, then type. Any font installed on your computer works, with height, bold / italic, alignment, letter spacing and rotation. Letters with holes keep them. Extrude to emboss, or cut to engrave. Select the text and press *Edit…* to change it later.
- **Project**: adds the model's outline to the sketch as shapes, either where the sketch plane cuts through the model or the model's shadow on the plane. An offset makes a matching lid, collar or gasket, e.g. +0.3 mm to fit over the part. Round outlines come in as real circles.
- **Use Edge**: click one of the part's orange edges to copy it into the sketch as a line or circle that stays on the edge.

Closed loops of lines and arcs become profiles, and when extruding or revolving you can pick
single regions under **Profiles**.

**Dimensions** work like SOLIDWORKS. Pick **Smart Dimension** (`D`), click what to measure,
move the pointer to where the dimension should sit, click, and type the value in the box
(✓ or Enter applies it, ✗ or Esc leaves it). What you pick decides the dimension: a line gives
its length, a circle its diameter, an arc its radius; two points or a point and a line give the
distance between them, two lines their angle (or the distance between them when they're
parallel). Where you move the pointer decides horizontal, vertical or along the line, and for
an angle which side is measured. Each dimension is drawn on the sketch with extension lines and
arrows showing exactly what it measures; drag it to move it, double-click it to change it.
Sizes typed while drawing (a rectangle's width and height, a circle's diameter, a line's
length) become dimensions too.

- **Measure from the part**: the edges of the part are shown in orange: the outline of the
  face you sketch on, or where the sketch plane cuts the part, or the part's shadow on the
  plane. Click them (and the origin) like any sketch line or point to dimension from them or
  to snap and join to them; they don't move. When you edit the sketch after the part has
  changed, the edges are found again; one that's gone is shown red.
- **Colours**: black shapes are fully defined (dimensions and relations set their size and
  place), blue ones can still move, and red means relations that can't all be met. The panel
  and the status bar say *Fully defined* or how many more dimensions are needed. Tie a sketch
  to the origin or a part edge to fully define it.
- **Reference dimensions**: adding a dimension the sketch already sets would over-define it,
  so it's offered as a reference dimension instead: grey, in brackets, showing the size
  without driving it. Tick or untick *Reference* in the panel to switch.
- **Parameters**: type a parameter name or an expression (`width`, `=width/2 + 3`) as the
  value. The dimension turns purple, and changing the parameter in Edit › Parameters…
  updates the sketch and everything built from it.

**Sketch relations**: Coincident, Horizontal / Vertical, Parallel, Perpendicular, Equal,
Tangent, Concentric, Midpoint, Fix, Symmetric. Lines you draw are joined and kept
level / plumb automatically. Change a dimension and the shape follows; drag points or shapes
with the Select tool and the constraints hold. Small glyphs (H, V, ∥, ⊥, =, T, ◎…) show
each constraint: click one and press Delete to remove it, or use the list in the panel.

**Snap-fit** (Create; not offered in 2.0, where older Snap-fit steps still rebuild): a thin arm that stands up from a face, with a hook at its tip, so a
part can click into another. Pick the face with *On*, then set the arm length, width and
thickness and the hook height. *Position X / Y* is where the arm's foot sits on that face.
The hook sticks out by one arm thickness. The arm is joined to the body you choose
(*Bodies*), or made as its own part with *Operation: New*. Make the arm a bit thicker if
it snaps off when printed.

**Living hinge** (Shape): a thin slot cut across a block, leaving a thin strip of plastic
under it that bends like a hinge. *Position* sets where the slot is along the face, *Slot
width* is how wide the gap is, and *Hinge thickness* is the strip left under it (0.5 mm is
a common choice). The strip must be thinner than the block, or the tool refuses.

**Mesh**: Repair (quick fix, or rebuild as one watertight solid), Simplify, Remesh (even
triangles of a chosen size), Sculpt brushes (Smooth, Flatten, Inflate, Deflate), Separate
(one body per loose piece), Remove Bodies, To STEP (uses SolidCraft's Convert Mesh, for
blocky mechanical parts).

**Inspect**: Measure, Section view, Properties (size, volume, triangles, print weight).

**Section view** cuts the view open so you can look inside. Pick the axis (X, Y or Z), drag
the slider, and tick *Flip* to see the other side. Click **Done** and the cut stays on while
you use other tools. Turn it off and on with the **Section** button at the right of the view
bar, the `X` key, or *View › Section View (X)*. *View › Edit Section…* moves it again, and
*View › Remove Section* (or *Remove cut* in the panel) takes it away. Cancel or `Esc` puts
back the cut you had before. The cut only changes what you see: export, Properties and
Measure still use the whole part, and it isn't saved in projects. **(2.0)** You can also cut
along any flat face or plane, and a *Distance* box and a drag arrow replace the slider.

**Output**: Export STL / 3MF / OBJ (selected bodies, or all visible bodies), Send to Bambu
Studio / OrcaSlicer / SolidCraft. In the web edition (and in 2.0 on the desktop too), Export
also writes **STEP (.step)** for CAD programs. Curves come out as flat faces, so a round hole is a ring of small flat strips:
it looks the same and opens as a solid, but it isn't a smooth curve you can edit in CAD. Use
it to bring a part into a CAD program, not to model curves there. The part must be closed
(no holes); Repair it first if the export says so.

## Keyboard

`Ctrl+K` or `/` search tools · `S` sketch · `E` extrude · `H` hole · `M` move · `F` fit · `X` section view on / off · `0`–`6` views · `Ctrl+Z` /
`Ctrl+Y` undo / redo · `Ctrl+S` save · `Ctrl+O` open · `Ctrl+I` insert mesh · `Esc` cancel ·
`Del` remove selected bodies. In a sketch: `L` line, `A` arc, `R` rectangle, `C` circle,
`P` polygon, `S` slot, `T` trim, `Ctrl+Z` undo the last shape.

## Parameters

Name a value once and use it anywhere: Edit › Parameters… (or Model tab › Parameters, or the
*Parameters* folder in the browser). Give each one a name and a value; a value can use other
parameters (`height = width / 4 + 5`). Then type the name, or an expression like
`=width/2 + 3`, into any number in a tool: an extrude distance, a hole diameter, a box size, a
move. Change a parameter and every step that uses it is rebuilt. Expressions are in mm (degrees
for angles) and can use `+ - * / ^ ( )`, `sqrt`, `min`, `max`, `round`, `sin`, `cos`, `tan`
and `pi`. A field with an expression shows it in purple; hover it to see what it comes to.
Parameters are saved in the project, and Ctrl+Z undoes a change.

## Units and theme

View › Units switches between millimetres and inches (you can type fractions like `1 3/8`).
Models are always stored in millimetres. View › Theme: Dark (the start), Light or Match
Windows.

## Autosave, recovery and updates

Your work is saved in the background every minute. If STL Editor closes unexpectedly, the
next start offers to recover it (also Help › Recover Unsaved Work).

Help › Check for Updates asks the project's GitHub Releases page whether a newer version
exists (only that public page is contacted; nothing about you or your files is sent). The
repository is set in Help › Update Settings (default: `natterman12/STL-Editor`; leave it empty to turn checks off). Only newer 1.x versions are
offered: STL Editor 2.0 is a separate download and never replaces 1.x by itself.

When there's a new version, **Update now** installs it in one click: the app downloads the
release, checks it against its SHA-256, swaps it in and starts again (unsaved work is kept for
Recover Unsaved Work). This needs the STL Editor folder somewhere you can write to, like
Documents or the Desktop. A copy run from a git checkout pulls the new version instead (only
when it has no changes of its own). When a newer Support Fins engine has been downloaded,
Help › About Support Fins has a *Restart now* link.

## Web edition

The web edition is the same editor running in your browser. Your files are opened from and
saved to your computer; nothing is uploaded.

- **Open / Import** show your browser's file picker; you can also drag files onto the window.
  Both editions open STL, OBJ, 3MF, PLY, OFF, GLB and glTF (a `.gltf` file must have its data
  embedded; use `.glb` otherwise).
- **Save** in Chrome and Edge asks where to save the first time, then saves straight back to
  that file. Other browsers download the project to your Downloads folder each time.
  **Export** always asks (or downloads).
- **File › Recent** lists the last ten projects and meshes. In Chrome and Edge it reopens the
  file itself (the browser may ask for permission again); other browsers keep a copy of files
  up to 25 MB in the browser so they can be reopened.
- **Autosave:** unsaved work is copied into the browser every minute and whenever you switch
  away from the tab. If the tab closes or crashes before you save, the next visit offers to
  recover it (also Help › Recover Unsaved Work). Clearing the site's data in your browser
  removes these copies.
- `.stlx` projects move freely between the web edition and the desktop app.
- **Text** comes with the DejaVu fonts. *Add a font file…* in the font list adds a `.ttf`,
  `.otf` or `.woff` font (pick the bold and italic files too if you want those); the browser
  keeps it for next time. In Chrome and Edge, *More: fonts on this computer…* uses your
  installed fonts (the browser asks first).
- **Offline and installing:** after the first visit the editor works without an internet
  connection. In Chrome and Edge, Help › Install STL Editor (or the install icon in the address
  bar) adds it to your apps; the installed app can open `.stlx`, STL and other mesh files from
  your file manager. When a new version is published, a bar offers to reload into it.
- **Tablets and phones:** one finger orbits, two fingers zoom and pan. While sketching or
  sculpting, one finger draws and two fingers move the view. Double-tap a face to sketch on
  it. On narrow screens the Browser panel opens with the *Bodies* button and tool settings
  slide up from the bottom.
- **Desktop only:** Send to Slicer and To STEP (the SolidCraft conversion, which makes
  smooth solids). Their buttons are dimmed and point you to the download. Export › STEP is
  in the web edition only, as flat faces (2.0 has it on the desktop as well).
- **Hollow, Repair › Rebuild and Remesh** take a few seconds on big models. The browser has
  less memory than the desktop app, so *Fine* quality on a very large model may ask you to
  pick a coarser setting.
- Settings (units, theme) are remembered by your browser.

## Projects

**Save** writes a `.stlx` project with the original meshes and the full timeline, so every
step stays editable. **Export** writes plain mesh files for slicers.

## Notes and limits

- Bodies that aren't watertight (shown "needs repair" in the Browser) display and export,
  but must be repaired before editing.
- Fillet and chamfer on mesh edges aren't available: STL files have no real edges. For blocky
  parts, use To STEP and finish them in SolidCraft.
- Hollow, Shell and Repair › Rebuild work on a voxel grid. Use Quality › Fine for small details.

## How it works

A local Python engine (Manifold for booleans, trimesh/scikit-image for repair and voxel
work) serves a three.js interface shown in a desktop window (pywebview / WebView2).
The web edition runs a JavaScript port of the engine (Manifold compiled to WebAssembly)
inside the page. Nothing leaves your computer in either.

2.0 is one program written in Rust, with the same engine in the desktop app and the web
edition. Help › About lists what it is built with.

Libraries: manifold3d (Apache-2.0), three.js (MIT), three-mesh-bvh (MIT), trimesh (MIT), Shapely (BSD-3),
scikit-image (BSD-3), SciPy (BSD-3), NumPy (BSD-3), fast-simplification (MIT),
pywebview (BSD-3); in the web edition also fflate (MIT), opentype.js (MIT) and the DejaVu fonts (free licence).

---

STL Editor is free and made in spare time. If it's useful to you, you can
[support it on Ko-fi](https://ko-fi.com/natterman12).
