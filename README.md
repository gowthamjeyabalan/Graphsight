<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/graphsight-logo-dark.svg">
    <img src="assets/readme/graphsight-logo-light.svg" alt="Graphsight" width="480">
  </picture>
</p>

A fast native desktop app (Rust, egui + OpenGL) for exploring graphs stored in **CSV** and **JSON** files.
Load an edges file and, optionally, a nodes file with attributes; colour, size, filter and sort the graph by
those attributes; switch between layouts; export PNG / SVG.

Designed for graphs of roughly 1 000 – 10 000 nodes. Measured on a 2-core cloud VM with a 10 000-node /
50 000-edge graph: load + metrics 88 ms, force layout converges in ~3 s, one UI frame costs ~6 ms of CPU.

Graphsight was called **Grapht** before version 1.0. Sessions saved as `.grapht` still open, your settings, recent
sessions and workspaces move over by themselves, and the 1.0 installer upgrades an installed Grapht in place. The look
follows the **GJ Design System**.

## Download

Ready-made Windows builds are on the repository's **Releases** page:

* **Installer** — `graphsight-setup-x64.exe` installs Graphsight for your user account (no admin rights needed; it can also
  install for all users), adds it to the Start menu, optionally to the desktop, and makes `.graphsight` session files
  open in Graphsight. Running a newer installer updates the installed copy; uninstall from *Settings ▸ Apps*.
* **Portable** — `graphsight-windows-x64.zip`: unzip it and run `graphsight.exe` (no install needed).

Windows may show a SmartScreen warning for an unsigned app; choose *More info ▸ Run anyway*. Each file has a
`.sha256` checksum next to it.

## Build and run

Windows:

1. Install Rust from <https://rustup.rs> (accept the default MSVC toolchain; it will ask you to install the
   Visual Studio C++ Build Tools if they are missing).
2. In this folder: `cargo build --release`
3. Run `target\release\graphsight.exe` (or `cargo run --release`).

macOS / Linux: the same `cargo build --release`. (Linux needs the usual X11/Wayland + Vulkan or OpenGL libraries.)

Optional: `cargo run --release -- --edges sample/edges.csv --nodes sample/nodes.csv` opens the sample straight away.
The first build downloads and compiles ~450 crates (several minutes); later builds take seconds.

## Workspace, panels and sessions

The window is a docking workspace in an Apple-style dark theme (Inter typeface). The default arrangement:
Data / Layout / Appearance / Subgraph tabs and Filter / Analysis / Query tabs on the left, the graph in the middle, the node table
along the bottom, and the inspector and legend on the right.

* **Move panels:** drag a tab by its title onto another panel to tab them together, or onto an edge to split; drag the
  dividers to resize. Right-click a tab for *Close panel*; bring panels back with **View ▸ Panels**.
  **View ▸ Reset panel layout** restores the default (use it, or View ▸ Panels ▸ Query, if you saved a layout before the Query panel existed). The arrangement is saved automatically (in
  `%APPDATA%\Graphsight\layout.json`) and restored at the next start.
* **Sessions:** **File ▸ Save session** (Ctrl+S) writes a `.graphsight` file with the loaded files and column mappings,
  all appearance / layout / filter settings, node positions and pins, the selection, hand-hidden nodes, the table
  sort and the camera. **Open session** (Ctrl+O), **Open recent**, or start `graphsight my.graphsight`. File paths are stored
  both absolutely and relative to the session file, so a project folder can be moved. The data is re-read from the
  original files, so edits to the CSVs show up when you reopen the session.

## Using it

**Loading data** — use File ▸ Open, or drop files on the window. Edge files are recognised by columns such as
`source,target` (also `from/to`, `src/dst`, …); node files by an `id` / `name` / `node` column. When the headers are
not recognisable a column-mapping dialog opens (source, target, optional weight, directed flag, node id). Comma,
semicolon, tab and pipe delimiters are detected automatically. Every other column becomes an attribute; numeric
columns are detected automatically, everything else is categorical. Nodes that appear only in the edge file are
still drawn (with empty attributes).

**JSON** — accepted shapes: `{nodes:[…], links|edges:[…]}` (D3 / NetworkX), Cytoscape `elements` (node positions
are kept), a flat array of edge objects (`source/target`, `from/to`, …), arrays of `[source, target, weight]`, and
adjacency maps `{"a": ["b","c"]}`. Nested properties are flattened (`a.b`).

**Computed columns** (usable everywhere an attribute is): `_degree`, `_in_degree`/`_out_degree` (directed),
`_pagerank`, `_kcore`, `_component` (weakly connected, 0 = largest) and `_community` (Louvain modularity, 0 = largest).

**Colour / size** — colour by any column (categorical palette, or a gradient with optional log scale / 2–98 %
clipping / invert; numeric columns can also be treated as categories). Size by any numeric column. Edges can be one
colour, take the source node's colour, blend both ends' colours, or be coloured by **any attribute of the source or
the target node** (computed ones too, e.g. `_community`), or by an **edge attribute**. Beyond colour, **Width by**
makes edges thicker by any edge attribute or source / target node attribute (numbers scale between a thinnest and
thickest width, categories step through them), and **Line style by** gives each category its own pattern (solid,
dashed, dotted, long dashes, dash-dot, fine dashes). Edge colours, widths and line styles get their own legend, and
they are kept in PNG and SVG exports.

**Edge attributes from both ends** — *Appearance ▸ Edges ▸ Edge attributes from both ends* makes a new edge attribute
from a node attribute at the two ends of every edge: the pair (`Design → Sales`), the pair either way round
(`Design – Sales`), *same* / *different*, either end's value, or for numbers the difference (target − source), the
difference ignoring the sign, sum, mean, smaller or larger value. The edges are coloured by it straight away, and it is
listed under *Edge attribute* like the columns of the edges file. It is kept in the session and made again whenever the
data is reloaded; the × next to it removes it.

**Filtering** — combine any of: search box (id and text columns; several values separated by commas, e.g.
`n12, n40, Pump` — a value that is exactly a node id finds that node only, other text finds ids and texts containing it;
*Select the N found* selects them all); per-attribute rules (numeric range, category
checklist); a free-form expression; hand-hiding (select ▸ Hide / Isolate). Filtered-out nodes are hidden or dimmed.
**Edge rules** (*Filter ▸ Edges ▸ Add edge rule*) do the same for edges: a range or ticked categories of any edge
attribute, including the ones made from both ends. Edges that fail a rule are hidden or dimmed like filtered-out nodes;
the nodes stay.

**Subgraph** — the *Subgraph* tab has two tools. *Show a subgraph* keeps only the nodes that match an attribute
(a numeric range or ticked categories), optionally with their neighbours 1–3 steps out, lays them out again and
hides the rest; switching it off brings the full graph and its layout back. If the matches fall apart into pieces,
*Join separate pieces* walks the full graph along shortest paths and adds the nodes needed to connect them (drawn
dimmer). *Highlight where a value changes* marks the connections whose two ends differ in any attribute (e.g. where
`Level` goes 1 → 2), rings the nodes on them, lists every kind of change with its count (click a row to see just
that one), and can show only the changes, also joined into one graph. Both respect the filter.

**Node coordinates and 3D** — in the *Layout* tab, *Place nodes by coordinates* puts every node at the X / Y values
stored in two numeric attributes (columns named x, y, z, lon, lat … are picked automatically), instead of running a
layout. Add a Z column and a *2D / 3D orbit* switch appears. The 3D view is a perspective camera: drag to orbit,
middle- or right-drag (or Space + drag) to pan, scroll to zoom towards the cursor, Top / Front / Side / Iso views, perspective or orthographic projection, double-click empty space or `F` to fit,
an axes gizmo in the corner, and nearer nodes drawn on top. Colour, size, filters, subgraphs and change highlighting
all work in 3D; clicking and Shift-drag selection work on what you see. Layouts and dragging nodes are off while
coordinates are used; switching them off brings the previous layout back.

**View toolbar** — floating buttons at the bottom of the graph: *zoom to fit* (`F`), *zoom to selection* (`S`, greyed
out until visible nodes are selected; one node is centred at a readable zoom, a group fills the view with padding),
*zoom to region* (`R`, then drag a rectangle; `Esc` cancels; it switches itself off after one use), *zoom in / out*,
*reset view* (`Home`) and *previous / next view* (`Alt+←` / `Alt+→`, a history that remembers each place the view came
to rest). In 3D a second row adds the drag mode (orbit / pan / zoom), Top / Front / Side / Iso views and a
perspective / orthographic switch. Camera moves glide (about 0.3 s; **View ▸ Animate view changes** turns that off) and
stop as soon as you scroll or drag. The view history is not saved in sessions; the camera and projection are.

**Selecting edges and orbiting around the selection** — clicking an edge selects it (Ctrl/Shift+click adds to the
selection, so nodes and edges can be selected together; `Esc` clears). In the 3D view, dragging to orbit then turns the
camera around the middle of whatever is selected (a selected edge counts with both of its ends) and keeps the selection
where it is on screen; with nothing selected it turns around the centre of the view as before.

**Full-screen graph** — the button in the top-right corner of the graph (or **View ▸ Maximise graph**, `F11`) makes the
graph fill the whole screen together with its view controls. The *Leave full screen* button, `F11` or `Esc` (after a
selection has been cleared) bring the panels back.

**Nodes table columns** — right-click a column header to hide it, Ctrl+click headers to pick several, or use the
*Columns* button above the table to tick columns on and off, hide the picked ones and *Show all* again.

**Walking the graph** — select one node and use the arrow keys (or right-click a node ▸ *Walk from here*; the
settings are also under *Query ▸ Walking*): **→** steps along an edge, **↑ / ↓** choose which
neighbour comes next when there are several, **←** goes back the way you came, **Esc** stops (a second Esc clears the
selection). Steps follow the edge directions (*Along arrows*), go against them (*Against*) or take any edge; places
not visited yet are offered first. The path is drawn over the graph as a numbered blue trail with rings on its nodes,
and thin lines show the next steps (the chosen one dashed), so the graph's own colours stay as they are. The rest of
the graph can stay *As is*, be *Dimmed* or *Hidden* (one setting, shared with routes, focus mode and downstream
waves). Clicking other nodes does not end the walk; the arrow keys go on from another node once it is selected. A small panel at the bottom left shows where you are and what is
next, and the view follows when the walk reaches the edge of the screen.

**Layers** — a small rounded panel at the top right of the graph (minimised it is only a pill, "2 layers").
The data opened first is a layer of its own, named after its file. The page icon opens **New layer**, with a slot
for the layer's **edges file** and one for its **nodes file** (CSV, or one JSON graph file for both); the layer is
drawn in the same graph. A layer missing one of its two files says so under its row, with a button to add it; the
layer's files can be changed later from its transparency settings (*Files…*) or its right-click menu. Each file's nodes stay its own: ids from a
layer's files get the layer's name in front (`pipes:V12`), so equal ids in two files are two nodes. Columns of the
same name in different files are one attribute. Deleting a layer of files takes them out of the graph.
**+** makes a layer from the selected nodes and edges (and the edges between the selected nodes); each layer's row
has an eye to switch it off and on, a lock (locked nodes and edges cannot be clicked, box-selected or dragged on the
graph), its transparency and an optional single colour for all its nodes and edges, and a bin. Double-click a name to
rename it; right-click a layer to add the selection to it or select what is in it. A node or edge is in one layer at
most. Right-click the graph with nodes selected ▸ *Put in a layer* does the same. Layers are saved in the session.

**Copying values** — with nodes selected, right-click the graph ▸ *Copy an attribute of the N selected* (or *Copy
values* in the Inspector) and pick an attribute: its values for all the selected nodes go to the clipboard, separated
by commas.

**Focus mode** — double-click a node: it and everything within a number of steps of it stand out, the rest is
dimmed (or hidden, or left as it is). **+ / −** or **Alt + scroll** take in more or fewer steps; **Esc** leaves.

**What's downstream** — *Query ▸ What's downstream*: from the selected nodes, everything they lead to (or what leads to
them, *Upstream*, or both), played wave by wave with ▶ and a step slider; the start and the front of the wave are
ringed, and the counts per step are listed. *Select all reached* selects it all.

**Path between two nodes, with the flow along it** — select two nodes and click **▶ Flow between them** (it appears
at the bottom left of the graph), or right-click a node ▸ *Flow from … to here*. The route between them lights up
and dots run along it from one end to the other; nothing else flows. The route stays while you click around, until
**Esc** or *Stop*; its panel switches the flow on or off, sets its speed, steps through the other routes and saves it
as a tour. *Query ▸ Path between two nodes* does the same from ids or names, along the arrows or any way, by fewest
steps or the cheapest by any numeric edge attribute (up to five routes, best first).

**Right-click menu** — right-click a node: *Focus here*, *What's downstream / upstream*, *Walk from here*,
*Route from here… / Route to here*. With nodes selected and nothing under the pointer: the flow between the two
selected, or what is downstream / upstream of the selection.

**Bottlenecks** — *Query ▸ Bottlenecks* finds the nodes and connections whose loss splits the network into pieces
(every connection taken as two-way), each with how many nodes it would cut off, largest first. Select them all, or
click one to go to it.

**Tours** — while walking, *Save this walk as a tour…* keeps the path. *Views ▸ Tours ▸ Play* goes along it with the
arrow keys (or Back / Next), with a note at each stop that can be written right there. Tours are saved in the session.

**Flow animation** — *Appearance ▸ Edges ▸ Animate the flow*: dots travel along the edges from source to target, at
the flow speed, faster or slower by any attribute (*Speed by*). Undirected edges carry dots both ways.

**Time bar** — *Filter ▸ Time*: choose an attribute holding dates (2024-03-12, 12/03/2024, 12 Mar 2024, Mar 2024,
a year, an Excel date number; with a time of day too) and a rounded bar appears along the top of the graph. It shows
days, months or years depending on how far it is zoomed (the scroll wheel over the bar zooms, Shift + scroll pans, the
*Days · Months · Years* chips jump to a scale, double-click shows all of it), with a small chart of how many nodes fall
in each period. Drag the vertical line: nodes dated after it are taken out like filtered-out nodes (dimmed or hidden),
or, with *Only the day / month / year under the line* (the period is chosen there, whatever the bar's zoom),
everything outside that period. ▶ plays time forward. The bar
and its place are kept in the session.

**Edges table and edge details** — the *Edges* tab (next to *Nodes*, or *Window ▸ Edges*) lists the edges on show
with their source, target and every edge attribute. Click a header to sort, a row to select that edge (Ctrl/Shift+click
adds), double-click to zoom to it. Resting the pointer on an edge in the graph shows its details in a tooltip, and a
selected edge is shown in the *Inspector*.

**Your own colours** — wherever the app picks a colour you can choose another one, and *Default* goes back:
the edge colour when edges are a single colour, the label colour and the graph background (*Appearance*), and every
category's colour, for nodes and edges alike, by clicking its swatch in the *Legend* (*Default colours* under the list
forgets them). A colour chosen for a value follows that column everywhere it colours by category. Besides the built-in
palettes, *Your own two colours* makes a gradient between two colours of your choice.

**Presets** — *Presets ▸ Save the current settings as a preset…* keeps the settings you have now under a name: the
appearance and your colours, the edge attributes made from both ends, the filters (node and edge rules, expression,
search) and the *Layout* tab: the layout, node coordinates and the 3D view, bounding boxes and how geometry is placed.
*Apply* puts them on whatever graph is loaded (settings for columns it does not have are skipped); a preset can also
be replaced with the current settings or deleted. Presets are kept in `presets.json` in the settings folder, so they
are there for every session.

**Named views** — *Views ▸ Save the current view…* keeps the view exactly as it is: everything a preset keeps, plus
the camera (2D or 3D), the section box, where every node is and which nodes are hidden. *Open* brings all of it back;
a view can also be replaced with the view as it is now, or deleted. Views are saved in the session file.

**Appearance** — *Settings* opens the settings window directly. Mode (System / Dark / Light), interface size, and a
*Translucency* section: a Windows 11 window backdrop (None, Mica, Mica Alt, Acrylic) and how solid the panels, the graph
and the menus / floating windows are. The backdrop needs Windows 11; with *None* the interface stays solid.

**Connection query** — the *Query* tab answers “how many X are connected to Y?”. Pick the first group (an attribute
and *is / is not / < / > / contains / starts with / is empty …*, or any node, or the node id), pick the second group,
and choose whether a connection has to run *either way*, *first → second* or *second → first* (undirected edges count
both ways). It says, for example, “2 of 4 Room nodes connect to Sensor nodes.” and “2 have no connection to Sensor
nodes.”; click a sentence, or the buttons under it, to select those nodes. *Only visible nodes* respects the filter and
subgraph. *Cross-tab* mode counts the connections between every value of one attribute and every value of another
(up to 40 values each) as a shaded grid; click a cell to select the nodes at both ends. The query is saved in the
session.

**Geometry from OBJ (Revit elements)** — *File ▸ Load geometry (OBJ)…*, dropping an `.obj` file on the window, or the
*Geometry* block under the coordinates in the *Layout* tab loads solids and draws them in the 3D coordinates view in the
nodes' colours, shaded. Every named object in the file (`o name`, or `g name` when there are no objects) is one solid,
and a node gets the solid whose name equals its value in the *Match by* column (the column with the most matches is
picked for you, the node id included). One solid per element (names are element ids) and one solid shared by many
nodes (names are family names or types) both work. *Place each solid*: **on its node** (the default: the file only gives
each solid's shape and size, it is centred on its node; a size factor helps when the coordinates are not in metres),
**in its box** (stretched to fill the node's bounding box), or **where the file has it** (the file is in model
coordinates, the same as the X, Y and Z columns). Solids too small on screen to matter are drawn as plain nodes. The
file and its settings are kept in the session (found again next to the session file if it was moved).
[`tools/revit/ExportGeometry.cs`](tools/revit/ExportGeometry.cs) is a Revit macro that writes such a file. A window
picks the elements by any parameter and its values (workset, category, family, type, level …) and the parameter that
names each solid; each solid is only a shape, centred on 0, 0, 0, in metres with Z up, and by default only the first
element of each name is written (one solid per family, say, shared by all its nodes).

**Node shapes** — *Appearance ▸ Node shape ▸ Shape by* gives each value of any node attribute its own shape: circle,
square, triangle, triangle pointing down, diamond, pentagon, hexagon, star, plus and ring (after ten values the shapes
repeat; missing values stay circles). Shape works together with colour and size, has its own key in the Legend and is
kept in PNG and SVG exports. In the 3D coordinates view the shapes become lit solids that turn with the camera: sphere,
cube, cone, cone pointing down, octahedron, pentagonal prism, hexagonal prism, star prism, 3D cross and torus (the
prisms and the torus stand like coins facing you). Nodes only a few pixels across are drawn flat, so large graphs stay
fast. Without *Shape by*, nodes are circles as before.

**Bounding boxes** — while the 3D view is on, a *Bounding boxes* block appears under the coordinates. Choose the six
numeric attributes that hold each node's box (minimum and maximum of X, Y and Z, in the same units as the
coordinates; columns named like `bbox_min_x` or `xmin` are found for you) and switch *Show bounding boxes* on. Pick an
attribute and tick its values to draw boxes only for those nodes, for example every `room` but no `hall`. Boxes can be
one colour or take their node's colour (so *Colour by* in Appearance colours them too), with sliders for fill opacity,
outline opacity and outline width, and a switch to hide the nodes and edges so only the boxes show. With *Shapes
fill their boxes* each node that has a box is drawn as its 3D shape stretched to fill that box (a cube becomes the box,
a sphere the largest ellipsoid inside it); lower the fill opacity to see the shapes clearly. Boxes follow the
filters and the selected node's box is highlighted. Boxes that lie far outside the nodes (placeholder values such as
-9999, a site outline) are counted in the panel and ignored when the camera frames the view; a box much bigger than the
view is drawn as an outline only. They are also drawn in PNG and SVG exports, and the settings are
saved in the session.

**Directed and undirected edges** — if the edges file has a column saying `directed` / `undirected` for each edge
(found automatically, or chosen in the import dialog), every edge keeps its own direction: arrows only on directed
edges, in/out degree, PageRank and the hierarchical layout all follow it.

## Headless export / scripting

```
graphsight --edges e.csv --nodes n.csv --layout group --group team --color team --size-by _degree \
       --filter 'score > 3' --size 3840x2160 --export-png out.png --export-svg out.svg
graphsight --help
```

## Code map

| file | role |
|---|---|
| `data.rs` | CSV/JSON readers, typed columns, column auto-detection |
| `graph.rs` | graph construction, adjacency, metrics (PageRank, k-core, components, Louvain) |
| `edgeattr.rs` | edge attributes made from the nodes at both ends (pair, same / different, difference …) |
| `geometry.rs` | OBJ solids: reading, matching objects to nodes by name, placing and shading them in 3D |
| `shapes.rs` | the ten node shapes: flat outlines, the solids for 3D, shading and drawing |
| `explore.rs` | focus mode and downstream reach, bottlenecks, routes between two nodes; their panels |
| `timebar.rs` | the time bar: reading dates, days / months / years, filtering by time |
| `layers.rs` | layers of nodes and edges, the layers panel on the graph, copying values of the selection |
| `walk.rs` | walking the graph with the arrow keys: the path, the next steps, going back |
| `presets.rs` | named presets of the appearance, edge attributes, filters and layout settings (`presets.json`) |
| `expr.rs` | filter expression parser/evaluator |
| `changes.rs` | finds the connections where an attribute changes, with per-value counts |
| `coords.rs` | node coordinates → positions, the 3D orbit camera (perspective / orthographic) and its projection |
| `query.rs` | the connection query: group conditions, direction, counts, cross-tab |
| `view.rs` | view tools: zoom to fit / selection / region, animated camera moves, view history |
| `toolbar.rs` | the floating view toolbar and its painter-drawn icons |
| `backdrop.rs` | the Windows 11 window material (Mica / Acrylic) behind the see-through window |
| `boxes.rs` | bounding boxes: the six min/max columns, which nodes get a box, box geometry |
| `subgraph.rs` | attribute sub-graphs, N-hop neighbours, joining separate pieces by shortest paths |
| `layout.rs` | static layouts and the Barnes–Hut force simulation |
| `model.rs` | session state: appearance, filters, selection, camera, per-frame draw list |
| `render.rs` | PNG (tiny-skia) and SVG export |
| `app.rs`, `panels.rs`, `canvas.rs`, `table.rs` | egui UI; the canvas draws nodes as textured quads and edges as meshes; the node and edge tables |
| `theme.rs` | fonts, colours, spacing and small widgets (switch, segmented control) |
| `dock.rs` | the dockable workspace: which panels exist, the default layout |
| `project.rs`, `config.rs` | `.graphsight` session files; per-user settings, recent files and saved panel layout |
| `assets/readme` | the logo files shown at the top of this README |
| `.github/workflows/release.yml` | tests, then builds the Windows exe, installer and zip and publishes a GitHub release when a `v*` tag is pushed |
| `installer/graphsight.iss` | the Windows installer (Inno Setup): Start menu entry, `.graphsight` file type, uninstaller |
| `vendor/egui_dock` | the `egui_dock` docking crate (MIT), ported to egui 0.37 (one-line change) |

`cargo test --release` runs the unit tests (130+), including headless UI tests that feed pointer, wheel and keyboard events
through the real egui code and validate the generated meshes. `cargo test --release bench -- --ignored --nocapture`
prints the large-graph timings.

## Known limitations

* Developed on Linux (including the real window under a virtual display) and used on Windows; not yet run on macOS.
* Labels are not included in PNG exports (SVG has them); curved/bundled edges are not implemented.
* Louvain communities are deterministic but not tuned (resolution is fixed at 1.0).
* The whole table is loaded into memory — fine for files of a few MB, not meant for multi-GB inputs.
* Sessions store file paths, not the data itself: moving or deleting the CSVs breaks a session (it opens with a warning).
