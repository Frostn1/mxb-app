# Changelog

> **Release tags in the public repo.** Until v0.20.35 the public Frostn1/mxb-app was synced by
> hand, so its tags v0.20.12 to v0.20.35 all point at one commit, the 22 Nov 2026 sync
> (`32b7c20b`), and v0.20.11 points at the same commit as v0.20.10 (`67ada637`, 18 Oct 2026).
> None of those tags holds its own release's source. They stay where they are: tags are never
> moved and the history is never rewritten. Since v0.20.36-beta.3 every release is synced as a
> commit of its own, and its tag points at that release's source.

## 2026-12-21

### Added
- **Animated paints for Animate, $1 each (control plane).** `GET /v1/web/paints`, `POST /v1/web/paints/checkout` and `GET /v1/web/paints/download` sell one paint (paint, bike, race number, font) for a GUID that already has Animate, and deliver it as `mods/bikes/<bike>/paints/<Paint>_<number>.pnt` to the buyer only. Orders are `animate_copies` rows with `item = 'paint'` (migration 0104); off until `MXB_PAINT_SHOP` is set.
- **Animated paint builder (control plane).** `buildPaint` makes one order's MX Bikes animated paint in the Worker: the buyer's race number (1 to 3 digits, block/italic/stencil/script) is baked into the design's Lottie as glyph outlines and onto the still, and the paint is packed as frostmod's `lottiepnt.py` does (byte-identical texture on a golden test). First template: KTM 450.

### Changed
- **Paint sale wired to the paint builder (control plane).** A paid paint's download is now the real numbered `.pnt`, built from `apps/paints/<paint>/<bike>/` and `apps/paints/fonts/<font>.ttf` in `ASSET_LOCKED` by `loadTemplate`/`loadFont`, and installed in the bike's game folder (`mods/bikes/<folder>/paints/`). `catalog.json` drops its per-bike `templates` paths and `fonts` map; a bike is offered only when it has a template.

## 2026-12-23 — fbx3edf v0.6.16

### Added
- **Auto-line hands.** In the GFX tab, under Grips, the button finds both grips on the model and puts the rider's hands on them, left and right mirrored. Grips that already sit on the bars stay as they are. When it can't place them well it fills nothing and says why. Nothing is written until you save. Grips linked to a part turn into numbers on Save, and the hands move the next time MX Bikes starts.

### Changed
- **Line up no longer asks which bike the model was built on.** Pick the bike you want and fbx3edf works out from the FBX where each part goes. If it can't tell, nothing is moved and the results say why. The Built on picker is gone, and so is `--built-on` on the command line.
- **Textures pack tighter.** The .edf usually comes out a bit smaller, with the same pixels. Converting takes a few seconds longer on a swap with many textures.

### Fixed
- **Line up left every part in place on real swaps.** With Built on at its default, a swap made for one bike and lined up on another came out unmoved. Its parts now move to the bike you picked.

## 2026-12-19 — fbx3edf v0.6.15

### Added
- **Use your own .shd.** Under Make missing .shd, **Use .shd** picks a .shd of yours. Every .shd fbx3edf writes then takes that file's blocks and values (shininess, reflection, envmap, repetitions), with each material's own bump, specular and reflection maps where your file had its map lines. The pick is kept and used by Convert and Many bikes until you press X to go back to the default. If the file is gone, the default is used and fbx3edf says so under the picker and in the model's notes.

## 2026-12-19 — fbx3edf v0.6.14

### Added
- **Dirt styles, picked by look.** Dirt has a Style picker with a thumbnail of each style, made with your amount, colour, clumps and wash: **Flat splash** (the new default) and **Caked** (the look up to 0.6.13). Your pick is kept like the other Dirt settings. On the command line: `--dirt-style flat|caked`.
- **Built on, for Line up across bikes.** Next to Line up on, pick the bike the model was made on, and each part (frame, steer and forks, swingarm) moves from that bike's mounts to the Line up bike's, so a model made on one make fits another. The default, Already lined up, leaves a lined-up model where it is. On the command line: `--built-on BIKE` with `--line-up BIKE`.
- **Each bike keeps its own output folder.** The folder you save to is remembered for the folder the FBX is in, so adding an FBX from that folder again switches Save to back to it.
- **A Christmas look** from Dec 1 to Jan 6: snow, a red Convert button and a hat on the name.

### Changed
- **The bigger mud spots are flat splashes now.** Testers said the big spots looked 3D, not like real dirt. In the Flat splash style a clump is an irregular blot with droplets and thin streaks thrown round it, soft at the edge, one plain colour that varies a little from splash to splash, with no painted light, shadow or wet core. The caked coat where the roost gathers mud is flat too. Frame 2 is still frame 1 plus more mud, and frame 3 frame 2 plus more. Caked is the old look, byte for byte.
- **Line up keeps the bars on the forks.** The steer and the forks are fitted as one piece, so they always get the same move. A part whose shape doesn't match the target's (under 65% within 1 cm) is left where it was converted, and the results say so.

## 2026-12-07 — fbx3edf v0.6.13

### Fixed
- **Line up on works on a stock bike whose folder has no model you can open.** With only paints in the bike's folder, or a model locked to another player, Convert's Line up on stopped with "the target bike has no readable model parts". It now fits on the stock bike, read in memory; nothing of it is written.

### Changed
- **Dropped zero-size triangles no longer fill the results.** The converter drops them quietly; the detail is in the log file.

## 2026-12-05 — fbx3edf v0.6.12

### Changed
- **The license screen shows a running sale.** While one runs, the regular minimum and suggested amounts are struck through next to the sale amounts, with the day it ends.

## 2026-12-05 — fbx3edf v0.6.11

### Added
- **The export script is found for you.** An FBX added on its own picks up the `export_script.ini` (or a `.txt` with a section) from its folder, a `.fbm` folder beside it, or a folder above. A script you already put in the slot is kept.
- **Written where the script says.** With a script and no output folder or name chosen, the model is written to the `.edf` the script's `[Hierarchy]` names, when every part names the same file and its folder exists on this PC.
- **Several texture folders.** The Texture folder is now a list, searched in order before a grey placeholder. A folder you saved before becomes the first one.
- **Time per phase.** Files written shows how long reading, welding, textures and writing took.
- **Warnings for dropped triangles and animation.** The report counts degenerate triangles dropped per mesh, and says when a model FBX carries animation, which a model `.edf` doesn't keep.

### Fixed
- **Normal maps shaded wrong along mirror seams.** Both sides of a UV mirror seam were welded into one vertex and their opposite tangents cancelled. Each side now keeps its own vertex and tangent, as fbx2edf.exe 1.32 does.

## 2026-12-06 — v0.20.36 — Fixes from your feedback

### Added
- **Start without the newest mods.** When the game closes within 30 seconds of a launch, MXB App names the mods added since the last launch that worked and offers to start without them. Start turns those mods off and launches again; Cancel leaves everything as it is.
- **Add a friend.** The Friends panel has a labelled Add friend button, and the add box is open while your list is empty.

### Changed
- **Every filter can be cleared.** The Mods source and category filters and the Servers region filter each have a way back to all.
- **Site checks wait for the game.** A site check that needs you no longer pops up over the game. It waits until the game closes.

### Fixed
- **Liveries and sound mods without a bike.** A livery or sound mod opened from a post's category now finds its bike. When no bike can be found, MXB App asks you to pick one instead of writing the files loose into `mods/bikes`.
- **Bike packs with paints.** A bike `.pkz` keeps the paints that came beside it, and a paints bundle under a name MXB App doesn't know goes to the bike you picked.
- **Presets with no track.** Applying a preset that names no track leaves your tracks alone.
- **Race mode track filter.** A FrostMod track filter left behind with no race session is removed.
- **Uninstall puts mods back.** Uninstalling MXB App puts back the mods it had set aside.
- **Secure content.** Tighter checks on the files MXB App uses for secure content.
- **Store sign-ins kept safe.** Your shop and hub sign-ins are kept in Windows Credential Manager (Keychain on macOS) instead of a file. Sign-ins you saved before move over the first time they are used. On Linux you sign in again after logging out of your computer.
- **Locked files open only for their owner.** A bike, paint or track locked to another player no longer shows a preview or card art. It shows as locked.

## 2026-12-05 — v0.20.35 — Screens on your bike

### Added
- **Draw on a part of your model.** A part textured with one of the frost_custom1 to frost_custom8 templates shows what an extension draws on that channel with `mxb.display.draw`: a canvas, picture, video or GIF, up to 512 x 256 and 30 times a second. Extensions need the new display permission. Three samples come with the SDK: a metrics dash, a video player and a GIF. Needs Game Integration 0.59.0 or newer.
- Extensions can ship MP4 and WebM videos.
- **Switch what a display shows.** In the game, `]` goes to the next and `[` to the previous: an extension hears the presses through `mxb.display.onButton`. The Video Player sample now comes with three clips and steps through them, showing each clip's name on the display for a moment. Needs Game Integration 0.60.0 or newer.
- **The track's layout for extensions.** `mxb.game.track()` gives the track's centreline from the game (FrostMod 0.61.0 or newer), so the Track Nav screen shows the whole map as soon as you're on track, with no lap to ride first. Jumps show up on it once you've ridden over them.
- **Screens on one display.** When several extensions draw on the same part, like the tablet on your bike, each one is a screen and `]` / `[` in the game step through them, so you never have to turn extensions on and off. Only the screen you're on draws, and its name shows on the display for a moment after each switch. An extension can have several screens: the Video Player's clips are one each, and it now plays on the tablet (`frost_custom5`).
- **Roadbook sample.** A rally roadbook screen for the tablet (`frost_custom5`): numbered boxes for the corners ahead with total and partial km, a tulip of each corner and one to three danger marks by how sharp it is, beside a big trip meter and your CAP heading. Built from the track's centreline, so it is there from the first second. It sits next to Track Nav in the `]` / `[` cycle.
- **Web screen.** A new sample puts a real web page on the tablet (`frost_custom5`), live while you ride: scrolling feeds and videos keep moving. Type the address in the Web extension's settings and press Enter, and the tablet switches to it right away, no game restart. The page loads in a hidden browser inside MXB App, without sound, and unloads when you switch to another screen. Extensions can do the same with `mxb.display.page`.
- **Click, scroll and type on the Web screen.** With the matching game integration, point at the tablet in the game and use the page as on a real tablet: click a YouTube video to play it, scroll with the wheel, type into search boxes. A bar along the top has Back, Home (the page in the extension's settings) and the address: click it, type an address or words to search, and press Enter. On a YouTube video the player's own controls show while the cursor is on it.

### Changed
- **Screen names on the display.** After a switch, the display shows just the screen's name ("Rev Limiter", "Track Nav") without the "Display: " in front. The Video Player's Synthwave clip no longer has a channel label drawn into it.
- **YouTube on the Web screen.** A YouTube video link now shows just the video, filling the tablet, without the YouTube page around it. Web pages also update as they draw instead of being photographed each frame.

### Fixed
- **Opening Presets closed the app** when a preset named a helmet, gear or bike whose `.edf` ends early, such as a file cut off mid-download. It no longer does.
- **Pip off in game.** Turning Pip off now writes `pet=0` and drops the bike spot, so Pip no longer rides on the bike after you switch it off. Turning it back on puts the bike spot back.
- **Screens at 30 frames a second.** Extensions drawing on a display (the tablet, gauges) ran at about 16 frames a second while MXB App wasn't the window in front, which is always the case while you ride. They now get the full 30, so videos and web pages on the tablet play smoothly.

## 2026-12-02 — v0.20.22 — No crash after installing a mod with the game open

### Fixed
- **The game closed right after installing a mod while it was open.** With Game Integration off, the app still asked whatever Game Integration copy was left in the game's plugins folder to load the new mod in game. An old copy does that with addresses from an earlier game version, and on the current one the game closed a few seconds after the install. The app now only asks its own Game Integration, the one it keeps up to date. With Game Integration off, the new mod shows up the next time you start the game.


## 2026-12-01 — v0.20.21 — Pip rides on your bike

### Added
- **Pip on your bike.** Settings > Appearance > Pip has a new "Rides on" choice: the screen as before, or the bars, the front fender or the rear fender, where Pip rides along as a small 3D chicken with your colour, hat, size and name. It bounces on landings, flaps in the air, holds on in turns and nods off when you stop. Only you see it. Needs Game Integration 0.58.0 or newer.

## 2026-12-01 — v0.20.20 — Put Pip anywhere

### Added
- **Pick where Pip stands in game.** Settings > Appearance > Pip shows a little screen with the spots Pip can use: the corners, the middle of each edge and above the speedo. Click one, or move Pip anywhere in game with F8 > P on the pause screen (arrows to move, Shift for bigger steps, F8 to keep it). Your own spot shows in the picker too. Needs Game Integration 0.57.0 or newer.

## 2026-12-01 — v0.20.19 — Dress up Pip

### Added
- **Make Pip yours.** Settings > Appearance > Pip now has a feather colour (8 to pick from), something for its head (a cap, a helmet, a crown or sunglasses), a size (S, M, L) and a name that shows when you hover Pip. A preview shows the look as you pick it. With Game Integration 0.56.0 or newer, the Pip that rides along in game wears the same look, and can show its name too.

## 2026-11-30 — fbx3edf v0.6.10

### Fixed
- **The window froze after adding an FBX.** With Type on Bike or Part, fbx3edf reads your mods folder for the Line up list, and that read held up the window, longer the more bikes you have. It now happens in the background ("Finding bikes…"), adding files shows "Reading files…", and if adding or listing fails you see why instead of a frozen window.
- **Dirt previews of big textures used a lot of memory.** Each slider move started another full-size preview and they all ran at once (over 4 GB for an 8K texture). Now only the latest one is made.
- **GFX: a grip point hid the grip.** Points are now a small see-through ring with a crosshair at the exact spot, the same size on screen at any zoom, so the bar and grip under them stay visible.

### Added
- **GFX: hands on the grips, always.** The rider's hands show on the grip points the way the game holds them. When the stock rider can't be read from your game folder, a plain glove stands in.

## 2026-11-29 — v0.20.18 — Bikelife installs

### Fixed
- **Bikelife bikes installed to Tracks.** Install to on a Bikelife download now opens a picker (by what's in it, Bikes, Rider), the button says where it goes, and bikes go to modsikes. A bike pkz renamed after its post is still recognised as a bike, and a bike post no longer shows as "Track".

## 2026-11-27 — v0.20.17 — MX Bikes beta21g

### Fixed
- **Secure tracks on beta21g.** The secure-content plugin knows the new game build, so the tracks it unlocks are back in the track list at startup on beta21g.

## 2026-11-25 — v0.20.16 — Clean uninstall

### Fixed
- **Uninstalling MXB App left FrostMod in the game**, so presets and the default rider gear kept applying. The uninstaller now finds every game folder MXB App used and removes only its own plugins (FrostMod and the secure-content plugin). Plugins that racing mode had turned off are put back. Mods, third-party plugins and profiles are not touched.

## 2026-11-24 — v0.20.15 — Pip rides along

### Added
- **Pip rides along in game.** With Game Integration on, Pip sits in a corner of the screen on track: it runs with the bike, gasps in the air, gets scared on a big jump or a crash, cheers a landing and falls asleep when you stop. Settings → Appearance → Pip turns it on or off, and F8 → P on the Esc screen moves it to another corner or hides it. Needs FrostMod v0.54.0, which installs on its own.

### Fixed
- **The Game Integration panel showed while riding.** With FrostMod v0.54.0 it shows only on the Esc screen: press Esc, then F8. On track it was also an empty dark box; its text shows now.
- **Pip covered dialog buttons.** Pip steps out of the way while a dialog is open. Drag it to any corner, or hover it and click × to hide it.

## 2026-11-24 — v0.20.14 — You choose what leaves your PC

### Changed
- **Updates wait for you.** A banner says when a new version is out, and it installs when you click Install and restart. Settings → Install updates automatically brings back unattended installs (off by default).
- **One switch for diagnostics.** Settings → Send diagnostics and crash reports, off by default. While it's off, crash reports stay on your PC; the crash bar can still send one when you click Send report.
- **No account until you need one.** Opening the app, or the Servers page, no longer creates an mxbsecure account. Friends shows a Turn on friends button; voice, paint sync, sign-in and the server queue create it when you use them.
- **Trainer repair is a button.** When trainer files that crash the game at track load are found, a bar offers Repair. Nothing in the game folder is rewritten until you press it.
- **Only the signed-in Steam account is read**, from Steam's own registry entry, not the list of every account that has used the PC.
- The installer shows the MXB App licence agreement, and the app ships THIRD-PARTY-NOTICES.txt with the licences of the open-source parts it includes.

### Fixed
- **Uninstalling removes the game plugins MXB App put in the game's plugins folder** (FrostMod and the secure-content plugin). Updates leave them in place.

### Security
- The Game SDK's local API refuses requests from web pages (an Origin check), sends no wildcard CORS header, and no longer accepts the token in the URL. WebSocket clients send it as the `mxb-token.<token>` subprotocol.

## 2026-11-23 — v0.20.13 — Friend profiles

### Added
- **Friend profiles.** Click a friend to see their rider and bike, their loadout with paint previews, where they're riding, and Join or Install & join. If their bike isn't installed here, Install opens a search for it. A button in the Friends header shows your own profile.
- **Join a friend by address** when their server isn't in the server list.
- **Presets show the rider and bike again**, live at the top and as a thumbnail on every saved preset. Parts you don't have draw as stock and are listed.
- **Mods that need another model.** A mod page lists the bike, rider gear or tyres the mod needs, and the install dialog warns about any you don't have. Find & install gets a free one; a paid one opens its store page. It never blocks the install.

### Removed
- My mods and Upload a mod.

## 2026-11-23 — Frost's Studio v0.11.1 — Plugins install where the game loads them

### Fixed
- **Install into MX Bikes puts a plugin in the game's own plugins folder**, where MX Bikes loads it. MXB Replay 1.0.2 needs this.

## 2026-11-23 — v0.20.12 — MX Bikes beta21f

### Added
- **MX Bikes beta21f.** Works with the game update from November 23. Update FrostMod to v0.53.0 for its fixes on beta21f.
- **Graphics preset** in Settings: Off, MXB Clean or MXB Photo, one click each. It installs the official ReShade and its effects, each checked by SHA-256, and Off puts back your own ReShade if you had one. In game, F9 switches presets, F6 turns depth of field on and off, and F11 saves a PNG.
- **Crash protection.** Settings → Crash protection lists the game crashes FrostMod stops and the ones it caught on this PC. Home shows how many it stopped this week, and a note after a session names any it caught. Hosting a dedicated server? Install or update FrostServer from the same page.
- **Game SDK.** Extensions can read live MX Bikes data from FrostMod, read-only, through a local API and an MCP server.
- **Paint sync can share model swaps** (Settings → Paint sync, off by default). Only the swap ids are shared, never model files; a rider whose swap you don't have stays stock.
- **Plugins tab** lists Game Integration (FrostMod) and what it does, even before it's installed.
- **Join passworded servers** through the game's own password dialog.
- **Pip**, a small pet in the corner. Turn it off in Settings → Appearance.
- **Build tab:** back up and restore your author key.

### Fixed
- Picking a colorway again clears an extension theme.

### Security
- Pages from the web shown in the app are sanitised and run under a content security policy.
- Coach's recorder is installed only if it is signed, and the app asks before updating it.
- A server's agent token is never sent over plain HTTP to another machine.

## 2026-11-23 — Frost's Studio v0.11.0 — Plugins from MXB App

### Added
- **Plugins installed in MXB App show in Studio**, so MXB Replay's panels appear once it's installed.
- Studio users can browse for or auto-detect the MX Bikes mods and profiles folder in Settings.
- **Hold Ctrl while moving or turning** (G or R) to step by 5 mm or 5°, as in Blender.
- Studio reads and writes the game's newer 3KCL lock, and uses it for new locks.
- Start over puts size, discipline and density in one column.

### Fixed
- **A bike exported from the game no longer shows back to front.** Its mount points — front and rear axle, handlebar, steering head — follow the base bike's own nodes, so the front wheel goes at the front and the handlebar on the steering head.
- **Store forks put the front wheel where the fork's axle is.** A Blends fork snapped into Front suspension brought its axle point along without the fork's rake, so the front wheel (and what hangs from it) sat straight under the fork's top instead of at the bottom of its legs. On a base bike facing the other way the wheel ended up behind the bike. A kit steer's handlebar and plate points are carried the same way, so levers, handguards and plates follow it.
- **R keeps turning past half a turn** instead of jumping to the other side at 180°.
- Tools Studio downloads are checked against pinned SHA-256 digests before they run.

## 2026-11-29 — fbx3edf v0.6.9

### Added
- **Click a dirt preview to see it big.** In Convert, under Dirt, clicking one of the preview frames opens it full size. Esc or a click outside closes it.

## 2026-11-28 — fbx3edf v0.6.8

### Added
- **Line up on** in Convert, for a bike or a part: pick one of the bikes in your mods folder and every convert puts each part (chassis, steer, fork, swingarm) where that bike's own part sits, so the model lands on its wheels without moving it in Blender first. The result lists how far each part moved; the Preview shows it on that bike's wheels. A model turned a quarter or exported in centimetres is turned and scaled back. Off by default. On the command line: `--line-up BIKE`.

## 2026-11-24 — fbx3edf v0.6.7

### Added
- **Clumps** in Dirt (50 % by default): soil fragments of every size, from specks to chunks, and caked mud where the roost and the shading gather it most. Each clump is lit on one side and darker in its wet core. On the command line: `--dirt-clumps PERCENT`.
- **Wash** in Dirt (40 % by default): mud washed away in streaks that run the way the bike rides, worked out from the model, and in thinner patches on high, exposed parts. On the command line: `--dirt-wash PERCENT`.
- The shapes are seeded by the texture, so a texture gets the same mud every time. At 0 % on both, the mud is exactly 0.6.6's.

## 2026-11-24 — fbx3edf v0.6.6

### Added
- **Roost** in Dirt (on by default, 60 %): the mud gathers where a bike's wheels throw it, worked out from the model's shape. More toward the back and the bottom, on the swingarm, the rear of the frame and engine and the underside of the rear fender; less toward the front and on top. At 0 % the mud is spread over the sheet as before. On the command line: `--dirt-roost PERCENT`.

### Changed
- **AO dirt is now 20 % by default** (it was 50 %): on a bike it also filled the inside of the engine and the back of the plates. Turn it up for parts with baked shading or an `_ao` map.

### Fixed
- **Dirt works when the textures are in the bike folder.** When the FBX was exported somewhere else, Dirt said the picture wasn't on disk and made no mud, so every Dirt setting gave the same model. It now looks for the picture where the conversion does: the FBX's folders, the output folder, then the Texture folder. The preview does too.

## 2026-11-23 — fbx3edf v0.6.5

### Added
- **AO dirt** in Dirt: a slider (0 to 100 %, 50 % by default) that puts more mud in the dark, shaded parts of a texture. It uses the texture's `_ao` map when there is one beside it, else the shading baked into the texture. At 0 % the mud is exactly what 0.6.4 made. On the command line: `--dirt-ao PERCENT`.
- **Textures tab:** checks your normal maps the way MX Bikes reads them and can write a fixed copy, and makes a spec map from your colour picture with a slider.
- **Many bikes and Variants plugins:** convert one part set into many bike folders at once, or several versions of a swap each into its own folder.

### Fixed
- **GFX: dragging a rider hand moves its grip.** It used to turn the whole view round the bike instead, and the hand stayed where it was.
- **`protection = 1` in an export script moves nothing again.** A neck chain converted with it no longer shifts in game.

## 2026-11-16 — v0.20.11 — Nobody disappears at the race start

### Fixed
- **Riders no longer vanish when a public lobby switches to the race.** MXB App could ask the game to reload its content while you were on a server, which drops every other rider. While you're on a server it now holds any reload until you've been off it for 5 minutes. New paints still show up live.

## 2026-11-14 — v0.20.10 — Extensions

### Added
- **Extensions tab.** Browse and install extensions: themes, extra tabs and tools that read your MXB data with the permissions you grant. Eight first-party extensions to start, including Coach Laps, Friends Online, Server Watcher and the Dunes theme.
- **Verified, Suggested and community extensions.** Verified ones are signed by mxbsecure. Community ones say who published them and that mxbsecure hasn't checked them, and ask before install. A file from outside the marketplace gets a stronger warning, and an update that wants more access asks again.
- **Publish your extension** from the Build tab or mxbsecure.com, and request Verified.
- **Build your own.** A developer kit, samples, docs and an MCP server for building extensions with an AI agent.
- **Blends shop:** download an earlier revision of a part.

### Fixed
- **mxb-mods Tracks:** the Beginner, Intermediate and Pro filters are gone (mxb-mods removed them); Tracks shows all tracks.
- **Track matching:** Walnut 2 is no longer matched to Walnut 1.

## 2026-11-13 — v0.20.9 — Plugins tab

### Added
- **Plugins tab.** Manage every MX Bikes game plugin in one place, and see which ones FrostMod already covers.
- **Coach: apply a suggested setup in one click.** Coach writes its suggested changes into your own setup file.
- **Aussie mode** in Game Integration settings (off by default).
- **Hosted servers:** league options, co-owners, Stop/Start, track upload and a join password.

### Fixed
- Tracks whose files write whole numbers as decimals load again.

## 2026-11-12 — v0.20.8 — Mac and Linux are back

### Added
- **Mac and Linux builds again.** Every release now ships a Mac (Apple Silicon) `.dmg`, a Linux `.AppImage` and `.deb`, and the Windows installer. The Mac app and the Linux AppImage update themselves like Windows does.
- **SHA256SUMS** on every release, to check a download by hand.

### Fixed
- **Game Integration off means off on Linux and Mac too.** The app no longer adds its secure-content module to the game under Proton or Wine when Game Integration is turned off.

## 2026-11-12 — v0.20.7 — Installs you can trust

### Fixed
- **Your own files are safe.** Restore all, presets, swaps and cleanups never delete a bike, paint or mod you added yourself.
- **Installs land in the right place.** Sound packs, tyre sets and mods wrapped in an extra folder go where MX Bikes loads them.
- **No more lag while installing.** The game reloads once instead of twice, folder scans no longer freeze the app, and progress updates are throttled.
- **"Waiting for you" clears** once you answer a pack's review.
- **mxb-mods ratings and Popular** come from mxb-mods' official API in batches, and the app backs off on errors instead of retrying in a loop.

## 2026-11-21 — fbx3edf v0.6.4

### Fixed
- **Textures are found wherever you export the FBX.** 0.6.3 only looked in the FBX folder, so a texture like bike.tga somewhere else came out grey. Convert now tries the path saved in the FBX, the FBX folder and its textures/tex folders, and the bike folder you convert into, matching the file name in any case and any common image type. If a texture is still missing it lists every place it looked.
- **Optional Texture folder in Convert.** Point Convert at a folder of textures and it uses it, and remembers the last one.

## 2026-11-20 — fbx3edf v0.6.3

### Fixed
- **Rider: the body shows in game.** A model converted as Rider showed only the helmet and boots in Bike Selection. Each bone was missing the bind data the game skins the body with, so nothing of the body was drawn. Re-convert your rider with this version.
- **Bike parts without a `[Hierarchy]` in the export script convert.** Bike parts used to refuse a script with no `[Hierarchy]`. Convert now uses the standard bike hierarchy for it, the same one PiBoSo's bike template has, and says so under the script.

## 2026-11-16 — fbx3edf v0.6.2

### Fixed
- **Liner: a fork in its own fsusp.edf lines up again.** It was moved with the frame, so the lower legs ended up off the fork tubes. When the new bike's fork is longer, the lower legs are stretched along their axis so the tubes still sit in them, with the axle on the new bike's axle.

## 2026-11-16 — fbx3edf v0.6.1

### Fixed
- **Riders on the community skeleton convert again.** A rig with a riderRIG_armour_end bone wasn't recognised as a rider, so the body came out invisible in game with the helmet floating. It's now picked as Rider and skinned like the stock rider. Re-convert with Type = Rider.

## 2026-11-15 — fbx3edf v0.6.0

### Added
- **Rider type.** Converts a rider FBX into rider.edf with its gfx.cfg, the way MX Bikes riders are laid out.
- **Liner plugin.** Frost Liner is now part of fbx3edf.
- **Dirt layers.** Mud layers for a texture without Photoshop.

### Fixed
- **Extra pieces on a rider, like a watch, follow the bone they belong to** instead of staying where they were in the FBX.
- **A posed armature is written at its bind pose**, the pose the game's animations start from.
- **A rig without riderRIG_armour gets one**, so the helmet, boots and armour have somewhere to hang.
- No more false "posed" and armour warnings on a rest rig, and the skipped end bones are one line.

## 2026-11-01 — fbx3edf v0.5.2

### Fixed
- GFX: Auto-line chain finds the sprocket again on a bike exported as one model. 0.5.1 read those bikes turned on their side, so the chain landed in the wrong place.
- Chain Maker: the Convert settings note shows its real values instead of placeholders.

## 2026-10-28 — fbx3edf v0.5.1

### Added
- Optimize textures, in Settings → Conversion. Off by default. High, Balanced, Small, Sharp or Original size; Smart keeps edges and text sharp. Normal maps are stored tighter and texels no UV reaches are filled. The result shows the size before → after. Command line: `--textures`, `--smart-textures`.
- Chain Maker in a Plugins tab: neck chains, converted with the Convert tab's settings.
- Preview is a top tab beside Convert and GFX.
- GFX tab: Blender-style controls. Shift for fine steps, Ctrl to snap, Esc or a right click puts the value back, G grabs a dot.
- GFX tab: the game's own rider hands, see-through, sit on the grip markers and follow them, so bars and grips line up with where the hands will be. Hands button to hide them.

### Fixed
- The GFX preview draws the whole bike, also when its model is in an encrypted `.pkz`.
- 3D view: clicking an axis ball snaps the view to it, Blender's way, and orbiting no longer stops at the top and bottom.
- Typing a grip value no longer hides its row halfway through.

## 2026-10-26 — fbx3edf v0.5.0

### Added
- Converts everything FBX2EDF does: Tracks (`.map`), Track collision (`.trp`), rider Animations (`.anm`) and Append to an existing `.edf`. Tracks and collision come out the same as FBX2EDF 1.32's.
- One Type dropdown (Bike, Part, Track, Track collision, Animation) picks what you convert; only that type's settings show.
- Make LODs (better FPS on full gates), in Settings. Off by default.
- Command line: `--type edf|map|collision|animation`, `--append`, `--lods` and the track and animation settings.

### Changed
- A clearer Convert screen, with a ✕ on each file to remove it.
- The shadow model follows the model's name, and the bike's `gfx.cfg` shadow lines point to it.

### Fixed
- Recalculate normals keeps sharp edges.
- A bike exported under one `model` empty with a `model.shadow` twin converts as a bike.

## 2026-10-25 — Frost's Studio v0.10.0 — New Bike tab

- New Bike tab: Outliner on the left, 3D view, Properties on the right. Turn parts, click a stage to go back, fits small windows.
- Blender controls: middle mouse orbit, Shift pan, numpad views, G move, R rotate, H hide, X remove, Ctrl+Z undo. Press ? for the list.
- Store Blends come in as just the full-detail model, and forks split into Steering and Front suspension and snap onto the bike.
- Split works on single-mesh parts.
- Settings grouped into sections. Blender path is under Paths and found automatically.
- Style Pack themes work in Studio.
- File menu moved into the Editor. Editor and Bike sit together in the top bar.
- New app icon. Selected items are easier to see.

## 2026-10-25 — fbx3edf v0.4.5

### Fixed
- GFX: Auto-line chain now also fixes a wrong chain `pos`, which made the chain hang to the ground.

## 2026-10-25 — fbx3edf v0.4.4

### Fixed
- `_s` spec maps plugged into Specular in Blender were added as an extra blended layer and washed out the paint. Bikes convert like they did before 0.2.3 again.

## 2026-10-24 — fbx3edf v0.4.3 — Your own shadow FBX

### Added
- **Use your own shadow FBX.** Put the bike's FBX and its shadow FBX in the list together and both are converted: the shadow FBX becomes the bike's shadow model, `model_s.edf` (`<name>_s.edf` for any other name), instead of one made from the bike. It's paired by name in the same folder: `bike_shadow.fbx`, then `bike_s.fbx`, then a lone `shadow.fbx` next to a single bike. The Files list shows the pair on one row (`bike.fbx + shadow: bike_shadow.fbx`), with a tick to leave the shadow FBX out. It's converted with the bike's scale, axes and export script, with no textures, and keeps its own parts and nodes by name. It's converted even when **Also make shadow model** is off, because you added it, and the screen says so. After converting, each bike says which shadow it got: `shadow model_s.edf from bike_shadow.fbx` or `made from the model`. On the command line, folders and files pair the same way, and `--shadow-fbx FILE` names the shadow FBX for a single model.

## 2026-10-23 — fbx3edf v0.4.2 — GFX on OEM model swaps

### Fixed
- **GFX: an OEM bike or a model swap on one is assembled.** An OEM bike keeps its .geom, which puts the fork, steer and swingarm in place, inside an encrypted .pkz that the GFX tab doesn't open. The parts were drawn apart. Now they're put together with the .geom from a folder beside the bike for the same bike (such as `<bike> config`) when there is one. Else the mounts are read off the model's own shape, the way Auto-line chain finds the sprocket: the axles, the fork tubes in the clamps, the steering stem and the frame's head tube. Anything it can't find, such as the swingarm pivot, uses a typical bike's mounts. On the 2025 KTM model swap it lands the steer, fork and front axle within about 1 cm of the KTM's own .geom, and the swingarm and rear axle within about 2 cm. The view says the placement is approximate and how confident it is. The gfx.cfg values you edit are still exact.
- **GFX: grips always show.** A grip gfx.cfg doesn't set shows as "Not set", with a faint dot where it would go. **Add grips** writes it to gfx.cfg, in the main copy and in the first-person copy when the bike has a first-person steer. The tab also says what in gfx.cfg keeps the grips from working, such as a block that's never closed with `}` or grips that aren't under `steer`.
- **GFX: a protected gfx.cfg is never written.** A protected model's encrypted gfx.cfg opens read-only (or not at all) instead of getting values written into it.

## 2026-10-23 — fbx3edf v0.4.1 — Shadow model, GFX textures, license fixes

### Added
- **Also make shadow model.** Converting a model can now write its shadow model too, `model_s.edf` beside `model.edf` (`<name>_s.edf` for any other name), the way the game's own shadows are named. It has the same parts and nodes in the same places, so steer, suspension and rider rigs line up, with no textures or materials. On by default for a bike. Name the file in gfx.cfg's `shadow` entries. **Lighter shadow** also merges vertices within 5 mm of each other, for a smaller file. On the command line: `--shadow-model`, `--no-shadow-model` and `--lighter-shadow`.

### Fixed
- **GFX: every texture on a converted model.** Flat-colour materials are embedded as small 16x16 textures, and the 3D view (and Preview) skipped them. The parts using them showed without a texture, and on some models the textures after them went onto the wrong parts. They all show now.
- **GFX: textures found the way the game finds them.** A texture missing from the model and the paint is looked for beside the model, in its paints and textures folders, then in the bike folder, in any letter case, as .tga, .dds or another image format. Any still missing are listed in the corner of the view. The number plate's texture isn't listed, since the game draws it.
- **GFX: first-person copy shown.** When gfx.cfg's first-person (`cockpit`) copy of the chain's engine sprocket, a grip or the exhaust differs from the main copy, the view draws it as a second, faint dot. In first person the game uses that copy, so a sprocket that looks right from the saddle can be in a different place in the view.
- **The license check no longer drops your license when the server can't answer.** A server error or an answer without a reason used to count as "no license" and deleted the license kept for offline use. Now only a definite answer from the license service ends it; anything else is "can't check right now" and a valid kept license keeps working.
- **The license agreement is no longer asked for on every start.** An older Frost Converter on the same PC and fbx3edf kept undoing each other's acceptance. fbx3edf now keeps every version you accepted in its own file and still honours the old one.

## 2026-10-23 — MXB Coach v0.1.27 — Live lap counts

### Fixed
- **Sessions you're still riding now update their lap count live; Refresh works.** While the game was still recording, the Sessions list could stay at an old lap count (5 laps on lap 21) until Coach was restarted.

### Added
- **Keep Coach on top.** A switch in Settings → General keeps the Coach window above the game instead of behind it. Off by default.

## 2026-10-23 — fbx3edf v0.4.0 — GFX tab

### Added
- **GFX tab.** Edit a bike's or FrostMod model's gfx.cfg next to Convert: grips, chain, levers, exhaust and the rider offset, with sliders and number fields, on the model in 3D. Every save writes the first-person `cockpit` copy too, and FrostMod reloads it in game straight away. It moved here from Frost's Studio.
- **Auto-line chain.** Finds the front sprocket on the bike's model by its shape and puts the chain's engine end on it. It shows how sure it is and the other parts it considered. A chain linked to a node (`link_obj`) gets plain numbers instead, so it reloads live.
- **Chain ratio warning.** A chain with `ratio = 0` doesn't scroll its texture in game. The tab says so and sets the stock 0.035 in one click.
- **Check for updates.** A button in Settings checks for a new version now instead of waiting for the next launch, and installs it from there.

## 2026-10-23 — Frost's Studio v0.9.0 — GFX moves to fbx3edf

### Changed
- **No GFX tab.** The gfx.cfg editor is now in fbx3edf (mxbsecure.com/converter), with auto-line chain added.

## 2026-10-22 — fbx3edf v0.3.3 — Gear that hangs from a rider bone

### Fixed
- **An export script's `rotation` now turns a one-model conversion.** In `[Hierarchy]`, `rotation = x y z` sets the model's root rotation and replaces Blender's axis turn, as `steer_rot` does for a bike part. Before, fbx3edf ignored it, as fbx2edf does. Use it for gear the game hangs from a rider bone, such as a neck chain or protection. The bone's X runs up the spine, so a chain built upright in Blender stood sideways in front of the chest. `rotation = 90 0 -90` hangs it round the neck. `0 0 0`, the bike template's value, still changes nothing.

## 2026-10-21 — MXB Coach v0.1.26 — French

### Added
- **French: the whole app and the coach's advice.**

## 2026-10-21 — fbx3edf v0.3.2 — Themes

### Added
- **Themes.** Light, dark or your system's, and the colorways from MXB App, in Settings → Appearance. The Halloween theme is free for everyone until October 31. Supporters and Style Pack owners get the pack's colorways and a custom accent colour, the same as in MXB App.

## 2026-10-20 — fbx3edf v0.3.1 — Live reload

### Added
- **Live reload.** After you convert, save the FBX again and fbx3edf converts it again with the same settings. A line above the files shows when it last updated. If a save doesn't convert, the last good .edf stays and the error shows. Turn it off in Settings.

## 2026-10-20 — fbx3edf v0.3.0 — Frost Converter is now fbx3edf

### Changed
- **New name.** Frost Converter is now fbx3edf, the next step after fbx2edf. Your license, settings and shortcuts carry over; the update moves them for you.

## 2026-10-20 — Frost Converter v0.2.4 — Pay what you want

### Changed
- **Pay once, at a price you choose.** Frost Converter is now a one-time purchase: $15 minimum, $25 suggested. It's yours to keep, on one PC at a time. The monthly plan is gone, and monthly subscribers have been moved to a lifetime license for free.
- **License agreement 2026-10-20.** Covers the one-time license. You accept it again on next start.

## 2026-10-19 — v0.20.6 — Halloween for everyone

### Changed
- **Halloween theme.** Free for everyone until October 31, in Settings → Appearance.

## 2026-10-19 — v0.20.5 — Shop purchases load

### Fixed
- **mxbikes-shop.com purchases.** After the shop's security check, your purchases now load even if you close the check window yourself. The app sees the signed-in page and closes it for you.
- **Downloads in the shop window.** A download you click inside the shop window is saved to Downloads, with an Install button, instead of going nowhere.

## 2026-10-19 — Frost Converter v0.2.3 — Reflection maps, logs

### Fixed
- **Texture names with spaces.** A .shd that names a map with a space in it ("SRSCHRUM Honda_r.tga") lost that map; it now keeps the whole name.
- **Reflection maps from Blender.** A reflection map wired to Blender's Specular IOR Level is now carried over, like fbx2edf does.

### Added
- **Logs.** Frost Converter writes a log file, and Settings has Copy logs and Share logs for support.

## 2026-10-19 — Frost Converter v0.2.2 — Lifetime license

### Added
- **Lifetime license.** Buy Frost Converter once for $39 instead of $7.99 a month. It never expires, runs on one PC at a time like the monthly one, and covers Frost Converter only.
- **Switch to lifetime.** Subscribers can switch from Settings or the store page. What you've already paid counts toward the $39, and the monthly subscription stops.

### Changed
- **License agreement 2026-10-19.** Covers the lifetime license. You accept it again on next start.

## 2026-10-18 — v0.20.4 — Halloween, supporter perks, track names

### Added
- **Halloween theme.** A new Style Pack theme for supporters.
- **Supporter perks.** Supporters get a badge on their account, live shares and servers, plus the Style Pack's themes and accent colour. A Buy Me a Coffee membership grants it; the Style Pack can also be bought on its own.
- **A support card** in Settings, for anyone who wants to back the app.

### Fixed
- **Downloaded tracks keep their real names.** A name with spaces was saved as `%20`, so the game didn't see it or reported a track mismatch on join. Tracks also go in the folder their category names.
- **Server list sign-in.** The Servers tab no longer reports "auth" failures while the master server is still holding the last session.
- **Shop sign-in** shows mxbikes-shop.com's Cloudflare check instead of timing out in a hidden window.

### Changed
- **Latest version only.** An app far behind the current build asks you to update before it starts.

## 2026-10-18 — Frost Converter v0.2.1 — One PC per license

### Changed
- **One PC.** A license runs on one PC at a time. Signing in on another PC moves it there, once a week; the PC it left stops converting at its next check, or within 7 days offline.
- **License agreement 2026-10-18.** Says one PC instead of three. You accept it again on next start.
- **Settings.** The gear in the title bar, next to your Steam name: your account and subscription (renews or ends on, the card it's charged to, Manage subscription), Sign out (the Converter only), Show the Preview tab, Fast mode, and the license agreement.
- **Preview off by default.** The Convert/Preview tabs are gone until you tick Show the Preview tab.
- **Main screen.** Every option fits without scrolling, the Convert button sits at the bottom, and the ? beside Make missing .shd lists the .shd files it would write for the files you added.
- **App, not web page.** No browser right-click menu or browser keys (reload, print, back) in the window.

### Fixed
- **Dirt layers.** A texture's .lyr (its mud frames) is built into the model the way PiBoSo's fbx2edf does it, so dirt shows in game.
- **Sign-in screen** says Frost Converter, not MXB App.

## 2026-10-18 — Frost Converter v0.2.0 — Licensed

### Changed
- **Subscription.** Frost Converter now needs a license: sign in with Steam, then subscribe ($7.99/month) at mxbsecure.com/converter. It runs on up to 3 PCs and works offline for up to 7 days between checks. Without a license it opens on a paywall.
- **License agreement.** The first start asks you to accept the EULA. The ⓘ button in the title bar shows the version, your license and the full agreement.
- **Command line.** Needs the accepted EULA and a license from the app; without one it exits with code 3.

## 2026-10-17 — Frost's Studio v0.8.0 — Convert moves to Frost Converter

### Changed
- **No Convert tab.** FBX to EDF is now Frost Converter's alone (mxbsecure.com/converter). The Bike builder's hint points there.
- **Latest only.** Studio tells mxbsecure.com which version it is when it starts, so a build that is too old can be asked to update.

## 2026-10-17 — Frost Converter v0.1.7 — Weighted gear stays put

### Fixed
- **Weighted gear no longer follows a bone.** A necklace or prop that was weighted or parented to an armature in Blender is converted rigid again, as before 0.1.1; the skin is written only for a whole rider. Under More, Rider skin Off never writes one.
- **Bike invisible in game after 0.1.6 / 0.7.8.** A picture with no maps no longer gets a .shd written before converting. The converter baked that values-only .shd into the model, which 0.1.5 never did, so the .edf is the same as 0.1.5's again.

## 2026-10-17 — Frost's Studio v0.7.9 — Weighted gear stays put

### Fixed
- **Weighted gear no longer follows a bone.** A necklace or prop that was weighted or parented to an armature in Blender is converted rigid again, as before 0.1.1; the skin is written only for a whole rider. Under More, Rider skin Off never writes one.
- **Bike invisible in game after 0.1.6 / 0.7.8.** A picture with no maps no longer gets a .shd written before converting. The converter baked that values-only .shd into the model, which 0.1.5 never did, so the .edf is the same as 0.1.5's again.

## 2026-10-16 — Frost Converter v0.1.6 — .shd files stay with the model

### Changed
- **Shaders.** Convert no longer writes a .shd beside the .edf. Make missing .shd (on by default, under More) writes one only where a picture has none, in the model's folder where the converter reads it, and never writes over one. Files written lists them under Model folder. The Preview sliders edit that .shd and, with Watch on, convert again to carry the change.

### Fixed
- **Bike parts in Preview.** Parts now sit where they do on the assembled bike, placed by the .hrc files and the bike's .geom, instead of each at its own origin. Without a .geom the Preview says Not assembled.

## 2026-10-16 — Frost's Studio v0.7.8 — .shd files stay with the model

### Changed
- **Shaders.** Convert no longer writes a .shd beside the .edf. Make missing .shd (on by default, under More) writes one only where a picture has none, in the model's folder where the converter reads it, and never writes over one. Files written lists them under Model folder. The Preview sliders edit that .shd and, with Watch on, convert again to carry the change.

### Fixed
- **Bike parts in Preview.** Parts now sit where they do on the assembled bike, placed by the .hrc files and the bike's .geom, instead of each at its own origin. Without a .geom the Preview says Not assembled.

## 2026-10-16 — Frost Converter v0.1.5 — Named export scripts

### Fixed
- **Saved export scripts.** Save asks for a name, so a second script no longer replaces the first. The same name asks Replace?, and each saved script can be renamed or removed.
- **Shaders: Always / If none / Never.** Under More, Never writes no .shd and leaves the ones there alone; Always writes over them. The Preview then says No .shd.
- **Preview highlight.** Opening a .shd card no longer tints its material while you tune it. A Highlight tick, off by default, flashes the material for a moment when its card opens.
- **Preview textures.** Pictures are also found in the FBX's .fbm folder and beside the FBX, and a TGA the strict reader refused (a grey map with alpha bits set, for one) is read. A name with no file, and a file that can't be read, are told apart.
- **.shd files written on one line.** The Preview sliders now show the values of a .shd with its blocks on one line, as the Blender kit writes them, not the stock ones.

## 2026-10-16 — Frost's Studio v0.7.7 — Named export scripts, Gfx assembles again

### Added
- **Support card.** A small card asking for a coffee shows after an export or a track build, or every tenth launch, at most once a week. Remind me later and Don't show again are on it.
- **Supporter pack.** Settings has the supporter themes (Night, Works, Lime) and an accent colour, for accounts with the pack. A Buy Me a Coffee supporter links the email they paid with to get it.

### Fixed
- **Gfx assembly and wheels.** The Gfx tab takes a bike's .geom from its .pkz again, so the parts are assembled and the wheels and the Rear sprocket marker show. No texture is taken from the .pkz.
- **Saved export scripts.** Save asks for a name, so a second script no longer replaces the first. The same name asks Replace?, and each saved script can be renamed or removed.
- **Shaders: Always / If none / Never.** Under More, Never writes no .shd and leaves the ones there alone; Always writes over them. The Preview then says No .shd.
- **Preview highlight.** Opening a .shd card no longer tints its material while you tune it. A Highlight tick, off by default, flashes the material for a moment when its card opens.
- **Preview textures.** Pictures are also found in the FBX's .fbm folder and beside the FBX, and a TGA the strict reader refused (a grey map with alpha bits set, for one) is read. A name with no file, and a file that can't be read, are told apart.
- **.shd files written on one line.** The Preview sliders now show the values of a .shd with its blocks on one line, as the Blender kit writes them, not the stock ones.

## 2026-10-16 — Frost Converter v0.1.4 — Name the .edf, Preview and Watch

### Added
- **Output name for Convert.** When one model is converted, an optional name field sets the .edf's file name. Leave it empty for the usual name. `.edf` is added when missing, and characters Windows file names can't hold are removed. A bike's shadow stays `shadow_model.edf`, the .shd files keep their material names, and the .hrc files point at the new name. The command line has `--name NAME` too.
- **Saved export scripts.** Convert remembers the last export script you used and puts it back when the app starts. Save a script under its name to pick it again later from a short list, and remove the ones you don't need. They are kept in the app's own config folder, not next to your files.
- **Convert and Preview tabs.** Convert keeps the files, layout, output, name and export script, with the rarely used settings under More. After converting, Preview opens with the model, the .shd list beside the view (it scrolls on its own, each material opens on click and lights up in the view) and one Open folder in Files written.
- **Watch.** In Preview, tick Watch and the model is converted again whenever a source file is saved, so the view follows your export.
- **Textures found beside the model.** Preview looks for the pictures a model uses beside the .edf, in its paints and textures folders and in a Textures folder next to it, whatever their case, and lists the ones it can't find.

### Fixed
- **Blotchy Preview.** The Preview now uses the model's _n normal map, and its alpha as the specular mask, the way the game does.
- **Models drawn grey in the 3D view.** A mesh with an untextured black material, or a sheet whose name ends in _bump, lost its texture bindings.
- **Shock and spring textures.** Parts that sit a little further from their placement in the file get their own texture instead of the frame's.

## 2026-10-16 — Frost's Studio v0.7.6 — Gfx labels, Name the .edf, Preview and Watch

### Added
- **Gfx labels.** Each dot on the bike has a label (L grip, R grip, Engine sprocket, Exhaust, the levers), and hovering one shows its gfx.cfg key.
- **Gfx rear sprocket and chain.** On an assembled bike, a fixed Rear sprocket marker on the rear axle, in line with the engine sprocket, and the chain run between the two. gfx.cfg has no key for it.
- **Gfx reopens the last bike** when the tab opens.
- **Output name for Convert.** When one model is converted, an optional name field sets the .edf's file name. Leave it empty for the usual name. `.edf` is added when missing, and characters Windows file names can't hold are removed. A bike's shadow stays `shadow_model.edf`, the .shd files keep their material names, and the .hrc files point at the new name. The command line has `--name NAME` too.
- **Saved export scripts.** Convert remembers the last export script you used and puts it back when the app starts. Save a script under its name to pick it again later from a short list, and remove the ones you don't need. They are kept in the app's own config folder, not next to your files.
- **Convert and Preview tabs.** Convert keeps the files, layout, output, name and export script, with the rarely used settings under More. After converting, Preview opens with the model, the .shd list beside the view (it scrolls on its own, each material opens on click and lights up in the view) and one Open folder in Files written.
- **Watch.** In Preview, tick Watch and the model is converted again whenever a source file is saved, so the view follows your export.
- **Textures found beside the model.** Preview looks for the pictures a model uses beside the .edf, in its paints and textures folders and in a Textures folder next to it, whatever their case, and lists the ones it can't find.

### Fixed
- **Blotchy Preview.** The Preview now uses the model's _n normal map, and its alpha as the specular mask, the way the game does.
- **Models drawn grey in the 3D view.** A mesh with an untextured black material, or a sheet whose name ends in _bump, lost its texture bindings.
- **Shock and spring textures.** Parts that sit a little further from their placement in the file get their own texture instead of the frame's.
- **Gfx textures.** The Gfx tab draws a bike from its loose files only and never opens a .pkz. It looks for missing sheets in the folders around the model and says "Textures in a .pkz" when the rest could only be packed.

## 2026-10-15 — Frost Converter v0.1.3 — .shd files you can find

### Fixed
- **Every material gets a .shd.** A .shd is written beside the .edf in every layout, also for colour-only models. An existing one is kept unless Overwrite is ticked.

### Added
- **Files written.** After converting, a list of the files with Open folder.
- **3D view** of the converted model.
- **Shine sliders.** Shininess and reflection per material; the view follows and the .shd is saved.

## 2026-10-15 — Frost's Studio v0.7.5 — .shd files you can find

### Fixed
- **Every material gets a .shd.** A .shd is written beside the .edf in every layout, also for colour-only models. An existing one is kept unless Overwrite is ticked.

### Added
- **Files written.** After converting, a list of the files with Open folder.
- **3D view** of the converted model.
- **Shine sliders.** Shininess and reflection per material; the view follows and the .shd is saved.

## 2026-10-15 — Frost Converter v0.1.2 — Convert for any object

### Fixed
- **Objects that aren't bike parts.** With the One model layout, a chain or any other object converts without asking for a bike part.
- **Export script drop.** A dropped export script goes to its slot, not the file list.

## 2026-10-15 — Frost's Studio v0.7.4 — Convert for any object

### Fixed
- **Convert for objects that aren't bike parts.** With the One model layout, a chain or any other object converts without asking for a bike part.
- **Export script drop.** A dropped export script goes to its slot, not the file list.
- **Track builder.** The start-over buttons no longer spill off the screen.

## 2026-10-13 — MXB Coach v0.1.25 — Cleaner racing line, cut markers

### Fixed
- **The racing line comes only from your fastest clean lap.** Crash, warm-up and cut laps no longer count. The line in the game clears when Coach is off or closed.

### Added
- **Track cuts.** A new panel shows where you cut, by marker.
- **Cut markers on the minimap** and **cut markers on the track** are two switches in Settings.
- **Recorder update prompt.** Coach asks you to update the recorder when it is older than 0.49.13.

## 2026-10-13 — Frost Converter v0.1.1 — Fewer game crashes

### Fixed
- **Fixes game crashes on some bikes.** Empty nodes like brake_lever and clutch_lever, duplicate materials and non-power-of-two textures no longer crash the game.

### Added
- **Export scripts are picked up automatically.** Drop an export script with your files and it is picked up automatically.

## 2026-10-12 — v0.20.3 — Mod browsing

### Fixed
- **Mod browsing from mxb-mods.com is more reliable.** Page loads no longer overlap, the page origin is checked, a failed load retries once, and the end of the feed is remembered.

### Changed
- **Mod listings load faster.** They come from the mxbsecure mirror first, then the site, then the in-app browser. The mirror is skipped when it is out of date or missing an item.

## 2026-10-12 — MXB Coach v0.1.24 — No more freezing on the session review

### Fixed
- **Coach no longer freezes on the session review.** Toggling the feel chips could leave the window Not Responding. Heavy work now runs in the background, and slow actions are logged.

### Added
- **Settings → Logs.** Save or share your logs.

## 2026-10-12 — v0.20.2 — Shop pictures

### Fixed
- **Shop pictures load again.** They now come from the shop's picture server, and old blocked pictures are cleared on update.

## 2026-10-11 — v0.20.1 — Mod pictures

### Fixed
- **Mod pictures load again.** They no longer wait behind MXB Hub pictures.
- **Missing covers.** Mods whose cover mxb-mods.com hides now show a picture from their page.
- **Track Studio start-over buttons.** They wrap on narrow windows instead of running off screen. Thanks to hiitsolive.

## 2026-10-11 — v0.20.0 — Shop pictures, OneDrive banner gone, better logs

### Fixed
- **Shop pictures load again.**
- **Blocked images retry after 5 minutes.**
- **OneDrive banner removed.** Mods no longer reload mid-game from OneDrive file changes.
- **Better crash and freeze logs.**

### Also in this release
Everything from the v0.20.0 betas: free plugins, Storage page, guided tour, FrostMod refresh by type, Use less RAM, 3D preset preview, tips, install from mxbsecure.com, mod uploads, NaN crash trap and the tyre folder warning.

## 2026-10-10 — Frost's Studio v0.7.3 — Convert fixes

### Added
- **Skipped-object report.** Convert lists the objects it skipped.
- **model.edf naming.** Option to name the bike model `model.edf`.
- **.hrc options.** Choose how the .hrc file is written.

### Fixed
- **Objects next to the chassis.** Parts beside the chassis, like the exhaust, now go into it.
- **.shd files.** Written in stock order, with shininess 6 and a reflection block.
- **Hidden objects and curves.** Now exported.

## 2026-10-10 — Frost's Studio v0.7.2 — See-through textures in Convert

### Added
- **See-through textures.** A texture with alpha now shows see-through in game (glass, visors, mesh). A Blender material's Alpha below 1, or an image in Alpha, is baked into the texture.
- **Colour key.** Textures named `CK_...` get hard cutout edges in place of see-through.
- **Shape animation.** Meshes named `<name>_shapeanim0keyN` become one animated mesh.

### Fixed
- **Grey reflection maps.** A grey RGBA `_r` map is read as grey, not as full reflection.

## 2026-10-09 — Frost's Studio v0.7.1 — .shd files and Gfx tab

### Added
- **.shd files in Convert.** Writes a .shd for each texture that has `_n`, `_r` or `_s` maps, so normal maps, spec and reflection show in game. Existing .shd files are kept unless you tick Overwrite.
- **Gfx tab.** Edit a bike's gfx.cfg on the model.

### Fixed
- **Shaders on embedded textures.** A .shd beside the FBX or in its .fbm folder is now used when the FBX embeds its textures.
- **Reflection and spec masks** are read from the map's alpha, as fbx2edf.exe reads them.

## 2026-10-09 — Frost's Studio v0.7.0 — Convert FBX to EDF

### Added
- **Convert tab.** Turns FBX files into EDF on your PC. Pick files or folders and convert them in one go.

### Changed
- **Converter output matches fbx2edf.exe 1.32.** Textures from .fbm folders, scale, rotation, merge, normals and bike parts now come out the same.

### Fixed
- **Bike builds no longer come out rotated or mirrored.**

## 2026-10-08 — v0.20.0-beta.6 — Tyre folder warning

### Added
- **Tyre folder warning.** Flags an empty tyre folder that crashes the bike list, with a Move out button. Also flags mods that replace a stock tyre.
- Crash reports include FrostMod's NaN tyre log when `nantrap=1` is on. Needs FrostMod 0.49.11.

## 2026-10-08 — v0.20.0-beta.5 — NaN crash trap

### Added
- **NaN crash trap.** Settings toggle, off by default. Logs where a physics NaN starts and sends it with crash reports. Needs FrostMod 0.49.10.

## 2026-10-08 — v0.20.0-beta.4 — Install from mxbsecure.com, upload mods, shorter text

### Added
- **Install from mxbsecure.com.** Install on a mod page at mxbsecure.com/mods opens the app and installs it.
- **Upload your mods** to the mxbsecure catalogue, and see them under My mods.

### Changed
- **Downloads use the mxbsecure mirror** when a mod is stored there.
- **Shorter text everywhere.** Settings, tips, the tour and dialogs are cut to a heading and one line.

## 2026-10-07 — v0.20.0-beta.3 — Paint sync first, tips, 3D preset preview

### Added
- **3D preview of a preset.** Each preset has a 3D button that shows its bike, livery, tyres and rider gear. You can spin and zoom it; editing stays in Frost's Studio. Missing parts are named, and locked parts show as stock.
- **Tips.** An occasional tip on the home screen, at most one per launch and never during a download or install. The first one is about paint sync. Settings > Tips lists them all and can turn them off.

### Changed
- **Settings are reorganised.** Paint sync is now the first card, with its status and one button that turns on everything it needs. Settings are grouped into Features, Setup, App, Advanced and About.

## 2026-10-07 — v0.20.0-beta.2 — Use less RAM

### Added
- **Use less RAM (compressed textures).** A new switch in Settings > Game Integration, off by default. With FrostMod v0.49.9 or newer, big textures are uploaded compressed, so MX Bikes uses about 1 to 1.5 GB less RAM on a track. Some surfaces can look slightly blockier. It applies the next time the game starts.

## 2026-10-07 — v0.20.0-beta.1 — Free plugins, guided tour, FrostMod refresh by type, install fixes

### Added
- **Storage page.** Lists leftover downloads, duplicate mods, and big or unused mods, so they can be cleaned up.
- **Download size before you install.** A mod's page and its install dialog show how big the download is, asked of the file host. Nothing is shown when the host will not say.
- **Guided tour of the install flow.** A short walkthrough of finding a mod, installing it and seeing where it landed.
- **FrostMod refresh by type** (FrostMod v0.49.8 and newer). The app can refresh just paints, just gear and paints, just tracks or just bikes, instead of reloading every mod. A secured bike paint asks for a bikes refresh. An older FrostMod keeps the full reload. FrostMod v0.49.8 also waits for an open bike chooser before it refreshes, which fixes a crash after a reload.
- **Install MEGA folder shares and www.dropbox.com links.** Both host forms now install like the other download links.
- **Where a mod landed.** After an install the app says which folder the mod went to and whether the game needs a restart.
- **Library lists bike liveries,** so they can be uninstalled.
- **Anonymous logging of Browse searches that find nothing,** so the catalog can fill the gaps.

### Changed
- **Plugins are free, and plugin keys are gone.** Every plugin, MXB Replay included, installs with your account. Settings → Plugins no longer has a Redeem box.
- **Settings warns when the mods folder differs from the game's default folder.**

### Fixed
- **Mod page: back button, site link, and Copy link.** A mod's page has its back arrow again, a "View on site" button for the mod's page on the catalog, and Copy link now copies that original page URL instead of an open.mxbsecure.com link.
- **Mods grid fills a maximised window.** The grid keeps loading pages until the window is full instead of stopping after 24 cards, and its cards grow on large windows.
- **Faster Load more on mxb-mods searches.** The author lookup no longer waits behind the listing and runs beside it, with its pages fetched together and a 4 second limit.
- **Catalog errors show up.** A rejected first page or a non-JSON answer is reported instead of leaving an empty grid.
- **Download hosts that answer 429 or 5xx are retried,** including Google Drive's confirm step.
- **A pack's paints folder is no longer nested inside a paints destination.**
- **Secure paint loading.** Paint lists are rebuilt at game start, unlocked files install, and the file extension is matched in any case.
### Added
- **User server deploy (control plane).** Invited Steam accounts can deploy an mxbserver or
  Legacy server in US East, US West, EU West, EU East or Oceania from servers.mxbsecure.com, and
  open it in MXB Servers. Servers go into slots on OVH VPSes ordered on demand under a monthly
  EUR spend cap; empty boxes are drained and flagged for cancelling by hand. Migration 0057
  (additive), `/v1/web/hosting/*`, `/v1/web/admin/hosting*`, `/v1/hosted/*`, `/v1/hosting/*`.

### Removed
- The old EC2 "Create a server" flow: `/v1/provision`, `/v1/fleet`, `/v1/images*`,
  `/v1/servers/:id/hello|bootstrap`, `/v1/agent.exe`, the idle reaper and the AWS code.

### Changed
- The admin and converter Steam ID lists moved from `wrangler.jsonc` to the Worker secrets
  `ADMIN_STEAM_IDS` and `CONVERTER_STEAM_IDS`.

## 2026-10-04 — v0.19.3 — Install folder fixes, OneDrive and ReShade checks, game logs in exports

## 2026-10-04 — v0.19.2 — Friends, model-swap crash fix, other-drive installs, honest ping

### Added
- **View-only and locked paints** (Settings → Paint sync). Mark any of your paints *View-only*: 
  riders on your server still see it, but their MXB App keeps it in a session-only store, deletes 
  it when their game exits (and at the next app start after a crash), and never offers it in the 
  library, an export, a share or their own published look. Apps older than this one are never 
  sent a view-only paint. Mark a bike paint *Locked* (needs Steam sign-in) and add a team by rider 
  name or GUID: MXB servers with `[paints] enforce_locks` show anyone else wearing it in stock 
  paint. Honest limits: this stops casual copying, not someone who copies the file while the game 
  is running or captures it from the GPU, and a lock means nothing on a stock server. Any synced 
  paint from another rider is now left out of the library, preset bundles and shares. Control 
  plane: `paint_policies` (migration 0051, additive), `GET /v1/paints/policies`, 
  `PUT /v1/paints/:sha/policy`, and the signed `GET /v1/servers/paint-locks` for servers 
  (`MXB_PAINTLOCK_SIGNING_KEY`; public key at `GET /v1/paint-locks/pubkey`).
- **MXB Servers can run a remote server from one native window.** The Lightsail connection now
  uses SSH for status, riders, installed tracks and private control credentials, so a remote
  server no longer asks the operator to paste an admin token. A dedicated Tracks tab uploads
  `.pkz` packages, selects the active track and safely deploys another `mxbserver` binary with
  rollback. Status adds live Practice, Qualifying, Warm-up, Race, next-stage and restart-stage
  controls. Settings use category navigation with clearer bot and compatibility descriptions;
  session, server identity and diagnostics are separated instead of forming one long stat list,
  and the shell now carries the MXB App-style product hierarchy.
- **FrostMod runs as a game plugin only (FrostMod v0.41.0 and newer).** MXB App now installs
  FrostMod as `plugins\frostmod.dlo` in the game folder, with a `frostmod.dir` beside it that
  points at MXB App's FrostMod folder, and it no longer starts `frostmod.exe`, the injector
  Windows Defender objects to. The plugin is copied in and kept current only while the game is
  closed; an update made during a session goes in when the game exits. The
  `frostmod_session.dlo` copy is removed, because the plugin reports the server itself.
  `frostmod_mods.txt`, the flag files and the server filter are still written to the FrostMod
  folder, and the flags box turns into the same files `frostmod.exe` used to write.
  FrostMod shows as running while the game is open with the plugin in it, and Start and Stop
  are hidden. The plugin is installed only in the active game, as the injector only served
  the active game. Turning Game Integration off removes the plugin and `frostmod.dir` from
  every game folder the app knows. `frostmod.exe` is no longer downloaded, and a copy still
  running from before is stopped and deleted. Going back to an older FrostMod removes the
  plugin. Older FrostMod builds work exactly as before.
- **MXB Servers, clearer:** one status per server (Online · N riders, Starting…, Offline, Unreachable (SSH)) with the detail on hover. Edit and Remove are in a ⋯ menu. The Settings page is grouped by topic, with plain labels, toggles, sliders and the defaults spelled out; advanced switches are collapsed, and session lengths and player slots are new. The admin token shows as "saved" with Replace and Remove, is tested as soon as it is saved, and a helper explains what it's for. The app now uses the mxbsecure "m" icon.
- **MXB Servers: Config tab.** Edit a server's ghost bots (count, skill, racing, lateral spread, bikes, laps, library and harvest), `[events] collisions` and the `[native]` switches as typed fields. The app shows the diff and checks the file with the server's own binary, then backs it up, applies it and restarts. If the server isn't ready afterwards, the backup goes back. Comments and everything else in the file are kept. It works over SSH for a systemd install or today's hand-started Lightsail process, and on this PC.
- Settings → Paint sync names the riders on your server who aren't sharing paints ("Not sharing paints: CaptiveDuck"): they need MXB App 0.19 or newer with paint sync on, and until then you see each other in stock paints.
- **MXB Servers (`apps/servers`), P1 of the mxbserver manager:** one window for every mxbserver with its health, session, time left, riders, build and uptime, plus a live log tail. It reaches each server over SSH, forwarding the loopback-only observe and admin ports, so nothing new faces the internet. Admin tokens live in the OS keychain. It is not released yet; run it with `bun run tauri:servers dev`.
- `packages/mxbsecure-ui`: the mxbsecure design tokens (colours, radius, Geist Mono, dark mode) copied from mxbsecure-web, plus the wordmark and a theme hook, for apps that wear the mxbsecure brand.
- **Saved servers.** Save any server by IP from the Online tab (the ⋯ menu, or the + beside
  Saved) with an optional name. Saved servers sit in their own row above the list as the usual
  server cards: rider count, ping and track when the server answers, Join, Wait in line, Copy
  and the star, and the same detail pane. A saved server the master doesn't list is asked
  directly, so its card stays live; one that doesn't answer shows as offline and Join still
  works. Move, rename or remove them from the card's menu. The list is kept in the app config
  as address, name and order only, and the port defaults to 54210 like Join.

### Changed
- **Auto race mode moves nothing with FrostMod v0.40.0 or newer.** It hands FrostMod a list of the tracks and bikes that stay (`frostmod_racemode.txt`), and FrostMod hides the rest from the game's own scan, so their archives are never opened. Ending the session just deletes the list. With an older FrostMod it still moves the unused mods aside as before.

### Fixed
- **A track install that fails no longer blocks joining from the Online tab.** When a server's
  track can't be installed — the download fails, nothing can be downloaded, or the install makes
  no progress for 90 seconds (30 for finding the download link) — the server says "Couldn't
  install this track" and offers **Join anyway** (the same join an installed track gets; the
  game handles a missing track itself), **Retry** and **Pick the track** (install it from a file
  you already have, then join). A track nobody hosts gets Pick the track next to Join anyway too.
  An install that was cancelled or dropped from the queue no longer leaves the server stuck on
  "Installing". One-click track installs also skip mxbikes-shop.com product pages that
  mxb-mods posts link next to the real file: the shop answers those with a Cloudflare 403,
  which is why LUMBERYARD failed to install while its MEGA link worked.
- **Archive entry paths are validated before extraction.** Every entry in a downloaded or
  dropped `.zip`, `.7z` or `.rar` is checked before anything is written, and an archive with
  any entry that would land outside the staging folder (a `..`, an absolute, drive or UNC path,
  an alternate data stream, a reserved device name) or that carries a link is rejected whole.
  The sweep that ran after extraction stays as a second check. `.pkz` unpacking in the viewer
  also refuses drive-qualified entry names.
- **MXB Coach: a supercross out lap no longer becomes a broken ghost lap.** The run from the gate
  to the line takes over a fifth of an SX out lap, and Coach only folded that fifth back before
  the line, so the rest of the run read as the end of the lap. Its trace then bridged 680 m with
  nothing, piled on one spot and flagged airborne (the gate reads as no ground). The in-game sheet
  built from it drew the line in the wrong place and called two ROLLs on a track full of doubles
  (Steezy Mx - SMX - Carson). Laps are now split where the position actually wraps.

## 2026-09-27 — v0.19.1 — Auto race mode, gear refresh and beta updates that find the next beta

### Added
- Windows builds of MXB App, Frost Studio and MXB Coach can be code-signed as Creste LLC
  through Azure Artifact Signing: the app, its installer and the `mxbsecure.dll` game plugin.
  It switches on once the Azure account is set up (see `docs/signing/SETUP.md`). Until then
  releases build unsigned, as before.
- **Auto race mode: load only what the server needs** (Settings → Game Integration, off by
  default). When you join a server from the app and the game isn't already running, the tracks
  and packed bikes that server can't use (its track and bike classes, from the server list) are
  moved to `mxbapp_disabled` before the game starts, so it mounts less and joins faster. Rider
  gear, paints, tyres, sounds, support packs, paint-sync paints, secured content, your selected
  bike and anything the app can't read always stay. A journal (`race_mode.json` in the app's
  data folder) records exactly what moved, and only that comes back: when the game exits, when
  paint sync leaves the server, if the game never starts, or on the next app start after a
  crash. Mods you parked yourself stay parked. Joins from the in-game browser are never
  touched, a mods folder on a different drive from `mxbapp_disabled` is refused, and a move that
  fails part-way puts back what already moved. Settings shows "Auto race mode: N mods set aside"
  while it's holding anything.

### Fixed
- With Beta updates on, a beta now finds the next beta of the same version. Every `v0.19.0-beta.N` carries bundle version 0.19.0, so "Check for updates" compared 0.19.0 with 0.19.0 and said you were up to date; it now compares the release tags.
- Paint sync asks FrostMod to re-apply paints whenever a rider joins or rejoins the server, not only when new paint files were downloaded. A rider who rejoined wearing paints you already had stayed on the default look.
- Settings cards use more of the window, and their button rows wrap instead of running past the card edge (About & updates' "Join the Discord" stuck out on narrow windows).
- The server detail window is wider, and its footer wraps (Copy server link turns icon-only on a narrow window), so the star button is no longer cut off.
- Server cards breathe: "Not installed" moved off the track line to a faded badge in the picture's bottom-right corner, the track name and bike classes get the full row, and chips with no real value ("Unknown", "?") are hidden.
- **Paints arriving mid-race no longer make the game hitch.** When paint sync (or you) put new paints into the mods folder, the folder watcher asked FrostMod for a full content reload, which rebuilds every track and bike list in the game. A change made only of paint files now asks for FrostMod's paint refresh instead, which rebuilds just the paint lists. Anything else still gets the full reload, and a FrostMod older than v0.39.0 still gets the full reload too, because that is the only way it picks paints up.

### Changed
- Installing a helmet, boots or rider model while the game runs asks FrostMod (v0.39.3 or newer) for a gear-only refresh, which rebuilds just the rider lists instead of every track and bike. Older FrostMod still gets the full reload.
- The Windows installer no longer contains the secure-content DLL. MXB App downloads it from its own release only when Game Integration is on and you own locked content, and uses it only if its SHA-256 matches the one built into the app. Turning Game Integration off removes the plugin from the game folder.
- Paints shared through paint sync are now kept on the control plane for a week after their last upload, instead of 24 hours. A paint is re-uploaded once it is 6 days old if its owner is still riding.

## 2026-09-27 — v0.19.0 — Automatic paint sync, and nothing injected into the game

### Added
- **Paint sync v2 (control plane).** Joining a server now sends your paint hashes once, and the control plane answers with only the paints it still needs from you plus everyone else on that server and theirs. A room per server pushes later arrivals and departures over WebSocket, so nothing polls. Servers are keyed by address, and a name seen in the in-game browser is matched to its address. Paints shared this way are kept for 24 hours. Older apps keep using `/v1/roster` and `/v1/paints` unchanged.
- Frost Studio has a new **Bike** tab, the start of a bike builder for modders who have parts but
  don't know Blender well. It finds the Blender you already have: installer, Steam or
  Microsoft Store, or you choose `blender.exe`. It then runs Blender in the background to
  open one part (`.blend`, `.fbx` or `.obj`) and shows what's in it: objects, their parents,
  triangle counts and size. Blender 4.2 or newer is needed. Studio doesn't ship or bundle it.
- The Bike tab now keeps a **part library**. Add parts (several at once) and Blender opens each one
  in the background, renders a thumbnail and records its attach points (empties). Studio
  guesses each part's role from its names (chassis, steering, front or rear suspension, front or
  rear wheel, levers, pegs and pedals); you can change it. The Bike section has one slot per role.
  Parts are kept in Studio's own data folder, and your files are never written to. A part whose
  file has changed or gone is flagged. Fixed: parts from a `.blend` reported every object at the
  origin.
- The Bike tab can now **put a bike together and build it**. Slot a part per role (chassis,
  steer, front/rear suspension, wheels, levers, pegs, plus handguards and a number plate), pick
  a template — an installed bike so the parts snap to its real mount points and rake, or
  Studio's own **placeholder bike** to try the builder with no parts of your own — and see it
  assembled in a 3D preview. Nudge any part in millimetre steps if it needs adjusting. **Build**
  writes a bike folder: the model, a low-poly shadow, the `.hrc`s and a `gfx.cfg`. With a local
  `fbx2edf` set up (`FROST_FBX2EDF`, for development) it converts straight to `.edf`; otherwise
  it tells you to finish at mxbsecure.com/convert.
- The Bike tab has a **Part Maker**: describe a part ("KTM-style wraparound handguards, orange,
  low profile") and it's built in Blender from a parametric template — handguards, a number
  plate, or grips — with sliders you can also move by hand. With a model set up in Settings
  (the same one Track AI uses; Anthropic accounts ask Sonnet 5) it reads the brief and can write
  Blender Python for parts no template covers, checked before it runs and shown to you first.
  With no model, the brief is read for its template and colour. Keep a part and it joins the
  tray with its role set, ready to slot in.
- The control plane can hand mxbsecure.com's FBX to EDF converter to invited accounts. It serves
  the converter only to signed-in Steam accounts listed in `MXB_CONVERTER_STEAM_IDS`, plus
  admins, and never to banned accounts. The files come from a new `mxb-fbx2edf` R2 bucket at
  `/v1/web/fbx2edf/*`, and `/v1/web/me` reports `converter` so the site knows whether to
  show it. The converter's own code is private and isn't in this repository.
- mxbsecure.com's GUID lock asks the control plane before it locks (`POST /v1/web/lock/permit`), and
  a file can no longer be locked to a banned GUID. The creator is told only that the file couldn't
  be locked, the same words as any other failed lock; the reason goes to the Worker's log
  (`lock permit refused`, with the creator's account, Steam id and the GUIDs asked for). Each
  creator may ask for 100 GUIDs an hour, so the refusal can't be used to scan the ban list, and
  running out reads the same way (migration `0044_lock_attempts.sql`). The locker still runs in the
  browser, so this stops the site as it is used, not somebody who edits the page; files already
  locked are unaffected.
- A ban now follows the PC as well as the account. MXB App, Studio and Coach report a one-way
  hash of the computer's machine id when they start and when they first create an account, and
  a new account or a new Steam account on a banned PC is refused like the banned one. The
  machine id never leaves the PC: the app sends only a hash of it, and the service scrambles
  that again with its own secret key before storing it. Deleting your account deletes it, banned
  or not, and the privacy policy says so. Off until the control plane's `MXB_DEVICE_SALT` is set
  (migration `0043_device_links.sql`).
- Bikelife in Browse: mxb-mods.com's street and wheelie category (supermoto liveries and
  builds, streetwear, packs) gets its own tab. It's listed from mxb-mods like every other
  category, and each download comes from the post's own links. Because the category mixes
  kinds of mod, each download opens the install review, which sorts every item into Bikes
  or Rider by what it is. A helmet or jersey paint on its own is now recognised as rider
  gear there, and when you drop it in, instead of being mistaken for a bike paint.
- Ban migrations `0038` and `0040` no longer carry any GUIDs: their seed data was removed and bans
  go through the admin API only. The rows they inserted stay in the database (D1 never re-runs an
  applied migration), and the tests use synthetic GUIDs.
- CI refuses any MX Bikes GUID not on `scripts/guid-allowlist.txt` (`bun run check:no-ban-guids`), so a
  real install's GUID, and above all a banned one, never lands in this public repository.
- Expose bounded beta21e TRH main-centreline projection for native server timing gates.
- MXB App, MXB Coach and Frost Studio can each be uninstalled from their own Settings. Type the
  app's name to confirm, and the app closes and removes itself:
  - Windows: its own uninstaller opens.
  - macOS: the app goes to the Trash.
  - AppImage: the file is deleted.
  - .deb/.rpm: you get the command to run.

  "Also delete my data" is off by default and removes only that app's settings, caches and logs.
  It's never the game folder, mods, recordings or another app's data. MXB App's data folder is
  also where Coach and Studio keep their settings, so that option is unavailable while either
  of them is installed.
- If MXBMRP3 (thomas4f's free HUD plugin: standings, timing, gap to your best, track map, radar)
  isn't in your game's `plugins` folder, the app suggests it. The suggestion appears on the last
  setup step and at the top of the app, and links to its official GitHub releases. "Not now"
  hides it for the session and "Don't ask again" for good. Settings shows whether it's installed
  and can turn the suggestion back on. The app only checks for the file. It never downloads
  MXBMRP3 or changes the game folder, and it checks again when you change the game folder or
  switch games.

### Changed
- **MXB App no longer injects anything into the game.** Windows Defender was quarantining the 0.18 installers because the app carried textbook DLL-injection code. Secured content now loads as a normal game plugin (`plugins\mxbsecure.dlo`), the same way FrostMod's session plugin does. Instant paint refresh now goes through FrostMod instead of the app starting a thread in the game. Instant paint refresh needs FrostMod v0.39.0 or newer; with an older FrostMod, a paint change shows at the next game start.
- Settings → Paint sync is now just the on/off switch. The **Publish**, **Sync**, **Remove synced paints** and manual GUID controls are gone: publishing, syncing and cleanup all happen on their own, and the panel only shows status.
- Paint sync now runs by itself for the server you're on. When you join a server, from the app
  or from the game's own server list, the app tells MXB App's service where you are and gets
  the other riders' paints. It then stays connected, so riders who join or leave later are
  picked up within seconds, and it leaves when you leave the server or close the game. Only
  what is missing is sent: your paints go up only if the service doesn't have them, and a paint
  already anywhere in your mods folder is never downloaded again.
- When two riders use the same paint file name for different paints, the one most riders on
  the server wear is installed; on a tie, the one who joined first wins. Each version is kept in
  the app's own data folder (never in the game's folders), so the file switches without a new
  download when riders come and go. Your own paint files are still never replaced.
- Paints received from other riders are removed once nobody you've ridden with has worn them
  for 7 days, and the app's stored copies are cleaned up on the same schedule.
- Paint sync needs Game Integration. With it turned off or not installed, the paint sync switch
  in Settings is greyed out and says why, and nothing is synced.
- Protected content you bought now plays offline for up to 30 days between check-ins, rather
  than forever. The app renews a signed key lease silently whenever it is online (at startup,
  after a Steam sign-in, when the game starts and every few hours while it is open), so a buyer
  who is online now and then never notices. A ban stops the renewal, and the app deletes the
  lease when it is told. New control-plane route `POST /v1/keys/lease`, signed with
  `MXB_VERDICT_SIGNING_KEY`; without the secret it answers 503 and nothing changes, because only
  a secure-content DLL built with the public key asks for a lease.
- The startup check that MXB App, Studio and Coach share now keeps a signed copy of the
  service's answer, in the folder all three share. An install that was never refused keeps
  working offline exactly as before; one the service refused stays refused offline, in every
  app, until the service says otherwise. The apps also ask again every half hour while open,
  and straight away when the service turns a request down for that reason. The control plane
  signs the answer only once `MXB_VERDICT_SIGNING_KEY` is set, and its refusals now carry
  `code: "blocked"` beside the unchanged message.
- MXB Coach is now just "Coach" in the app: the sidebar reads "Coach" with a smaller "by
  mxbsecure" under it, and the window, the overlay and the app's own messages say "Coach".
  It still installs and updates as "MXB Coach", so shortcuts, updates and Uninstall keep working.

### Fixed
- **Sync paints works again.** The public server book and the paint roster share `GET /v1/roster`, and the book answered first, so every sync got a list of addresses and failed with "missing field `riders`". The book now answers only when no `?server=` is given.
- Joining a server directly no longer brings up Steam's "additional command line options"
  prompt behind its launch splash. A Steam copy now starts through `steam.exe -applaunch`,
  found via the registry (falling back to the default install path), instead of a
  `steam://rungameid` URL or running the game's own exe.
- The in-browser locker route (`GET /v1/web/lockweb/<name>`) could be asked for `constructor`,
  `__proto__`, or another name inherited from `Object.prototype` instead of one of the two real
  files, and the lookup would resolve it anyway. It now checks the name is the object's own
  property first, so only `mxb_lockweb.js` and `mxb_lockweb_bg.wasm` are ever servable. The
  response is also no longer cached (`Cache-Control: no-store`), so a sign-out, an expired
  session, a ban, or losing creator standing takes the locker away immediately rather than up to
  an hour later.
- The Downloads history can no longer be wiped by a save that's cut short (a crash, a full
  disk, antivirus holding the file). It's written whole to a temp file and swapped in, and a
  save that fails is noted in the log.
- MXB Coach keeps one name for the setup it makes you. Every save used to create another copy:
  "Fast (coach)", then "Fast (coach 2)", "Fast (coach 3)". Coach now saves back onto the copy
  it wrote, provided you haven't changed that copy in the garage since and MX Bikes is closed.
  Otherwise it makes a new copy as before and saves onto that from then on. A setup Coach built
  from the game's default stays "Coach <track>" instead of becoming "Coach <track> (coach)".
- The MXBMRP3 suggestion stays in step everywhere it shows. "Suggest it again" in Settings
  brings the banner back, and "Not now" on the setup card also hides it on the dashboard. Its
  check no longer runs on the window's thread, so a slow or sleeping game drive can't freeze
  the app.
- Open track packages that carry helper files beside the track (generator or algorithm `.ini`, alternate
  layout `.rdf`) by selecting the folder-named `<track>/<track>.<ext>` entry.
- Accept track RDFs with no `holeshot` block; a present holeshot is still strictly validated.
- Match beta21e's track-manifest checks by excluding TRH C/D records from the first logical-count and byte-sum values while still validating them.
- When mxb-mods.com's Cloudflare check needs a click, the app now shows it in a small
  "Verifying access to mxb-mods.com" window instead of waiting on a hidden one that could never
  clear. Once it's done, mod pages load through that browser for the rest of the session, and
  after a restart for as long as the clearance lasts.
- Closing that window stops the app asking until you hit Retry, instead of quietly reopening a
  hidden window every minute.
- A mod page that can't load now offers "Open on mxb-mods.com" next to Retry.
- The mxb-mods.com browser window no longer pretends to be a year-old Chrome, which contradicted
  the Edge version WebView2 reports in its client hints. The app logs the real user agent at startup.

## 2026-09-24 — MXB Coach v0.1.20-beta.20 — Coached from your first good lap

### Fixed
- **Coaching starts on the lap after your first good one, with no game restart.** On a track
  Coach hadn't coached you on yet, you had to set a lap, quit the game and load the same track
  again before the cues, the gap and the ghost showed up. The recorder now picks up Coach's
  first sheet while you ride. This needs recorder 0.38, which Coach installs for you, and it
  now asks for that version.
- Live cues follow the session you're riding. On a track you'd ridden before, they were picked
  from a lap in your oldest session there.
- A lap that finishes less than 45 seconds after the last cue update no longer waits for the
  next one to be coached. Coach updates the cues as soon as the 45 seconds are up.
- Updating the cues while the game is reading them no longer fails now and then. Coach tries once
  more after a moment.

### Added
- Uninstall MXB Coach from Settings. Type its name to confirm, and it closes and removes itself.
  "Also delete my data" is off by default and only ever removes Coach's own settings, caches and
  logs, never your game folder or recordings.

## 2026-09-23 — v0.18.4 — Lighter navigation and background work

### Changed
- Built-in screens and their inner tabs stay warm during quick navigation, then release their
  hidden DOM after five idle minutes so repeated switches avoid image reloads without retaining
  every visited grid for the whole session.
- Heavy non-startup screens are loaded as separate frontend chunks, and Mods waits until it is
  opened before fetching its catalog or scanning the active library folder.
- Server discovery now runs its two-minute sweep only while Online is visible and wakes as soon
  as the player returns to it.
- Owned, Shop Purchases, Hub Purchases, and first-run library checks scan mod folders one at a
  time instead of competing for the disk.

### Fixed
- Switching between Online, Mods, Library, Garage, Settings, and their inner tabs no longer
  destroys and rebuilds already-loaded grids, preventing repeated Windows CPU and disk bursts.

## 2026-09-22 — v0.18.3 — Shop resolution and stability patch

### Added
- A strict plain-PKZ content reader for capture-free dedicated-server manifests, including RDF and TRH metadata validation.

### Changed
- Shared terrain helpers now consume the plain archive boundary and continue to reject protected content.

### Fixed
- Cached ARL Finals misses from the interim matcher are now retired immediately, so Round 01
  rechecks against the corrected Shop identity after updating.
- Shop matching now recognizes the `SPX ARL SX` and spaced `ARL FINALS RD 02` product names
  used by the current catalog, including compact server ids that omit the venue.
- Server ids such as `2026_ARLSX_RD09` and `2026_ARLSX_RD13` now resolve to their Shop
  products when the catalog spells the round as `2026 ARL SX ROUND 09` or `ROUND 13`.
- Image and legacy locked-archive work now has strict memory/concurrency budgets, preventing a
  large library or fast artwork scroll from accumulating unbounded downloads and decodes.
- Server browsing reuses a single indexed track-library snapshot and bounded artwork caches,
  avoiding repeated archive scans and preview work on each server refresh.
- Idle Shop and MXB Mods WebViews are destroyed after their request burst, Hub retries back off,
  and slow diagnostics/status polls can no longer overlap.
- Full-page loading states now use the reduced-motion-safe flashing mxbsecure `m` mark.
- Protected content is now opened exclusively by the in-game client; desktop archive readers reject
  it, and CI prevents private modules or plaintext opener plumbing entering the public tree.
- Server track matching no longer loads protected archives in parallel. Secured tracks match by
  filename, legacy GUID-locked previews are read one at a time, and ordinary tracks retain their
  bounded index/thumbnail path.
- Server cards and details now use the bounded image cache for remote artwork instead of retaining
  full-size store images in the WebView.
- MXB Hub requests that hit SiteGround verification now stay in WebView2's browser identity on
  Windows, with serialized checks and guaranteed window cleanup.

## 2026-09-21 — v0.18.1 — Shop pictures and a fresh cache

### Added
- Settings now shows MX Bikes' generated track-texture cache and can clear it after
  confirmation, reclaiming space without removing installed tracks or mods.

### Fixed
- Server cards and details now resolve MX Bikes Shop artwork from decorated server titles and
  canonical round ids; stale no-image answers expire so the corrected artwork can appear.
- On Windows, MXB Hub's anti-robot check keeps WebView2's real browser identity, so the visible
  fallback no longer turns into a delayed 403 page.

## 2026-09-21 — v0.18.0 — Everything in one place

### Changed
- The live look refresh now runs only on the game build it was built for. On any other build
  it stays out of the way, and everything else works as it always has.

### Added
- Settings can now show and clear MX Bikes' generated track-texture cache, reclaiming space
  without removing installed tracks or mods.
- Copy link on a server's page, and on a mod's page. Paste it in Discord and whoever clicks
  it lands in MXB App on that server's join dialog or on that mod. Anyone without the app
  gets a page telling them what the link was for and where to get it.
- Uninstall a mod straight from its page. Under Reinstall, on anything already in your
  Library, with the file going to the Recycle Bin like it does in the Library itself.
- The Library has an Owned list: everything you have bought on the shop and MXB Hub in one
  place, each saying whether it is installed yet.
- The Library has a Wishlist. Press Add to wishlist on any mod page and it waits there until
  you are ready for it.
- The download button in the top bar opens the queue: what is downloading now, how fast it
  is going and how long it has left, then everything waiting behind it.
- Downloads shows what is in flight above the history, with the same speed and time left.
- A mod waiting in the queue can be moved to the front, so it is the next one to start.
- Settings has an Accounts page. Steam, mxbikes-shop.com, MXB Hub and mxb-mods.com in one
  list, each with whether you are signed in, what the account is for, and its own buttons.
  mxb-mods.com needs no account at all.
- Buy something on a store and the app installs it for you. After it opens a store page it
  watches that store for about two minutes and queues anything new that shows up. Turn it off
  in Settings, Accounts. A purchase that lands later is still one Refresh away in Purchases.

### Changed
- A bike in the Library shows its manufacturer's badge, taken from the bike itself. Bikes
  that carry no badge still show the maker's name.
- Mods opens a tab you have already been on straight away, with the mods still there, and
  brings it up to date behind you instead of making you watch it load again.
- Pictures that could not be loaded are remembered, so the app stops asking the mod sites for
  them over and over.
- The screens are quieter. Panels are told apart by their background instead of an outline
  around everything, so what matters on a page stands out. On the light theme the page
  behind the panels is a light grey, which is what makes them read as panels.
- Sharing a preset is a quiet button next to the others on the card, instead of a
  highlighted one that pulled the eye away from the preset itself.
- The server list works out what every track is on its own, so a row has its name, picture
  and link without you opening it first.
- Setting up the app now asks you to sign in with Steam before it asks about folders, so
  sealed tracks and gear unlock on their own, anything you have bought is ready to install,
  and Ranked already knows who you are the first time you open it. It also stops asking
  where your folders are when it can find them itself.
- A bike card shows the maker's name where there is no picture in the mod, and a bike page
  opens on the bike itself, turnable, instead of a blown-up paint sheet.
- The Library lists your tracks, bikes and rider gear down the left, each with its count, and
  your folders under them. Click a folder to see only what's in it, or Favorites for the ones
  you starred.
- The Servers list view puts a server's details beside the list instead of over it. Click a
  row and the pane on the right fills with the track art, who's on, the session and the rules,
  and the same Join button the tile gives you. Picking the next row swaps the pane, so you can
  read two servers without closing the first.
- Browse, Shop and MXB Hub are one MODS screen. Pick tracks, bikes, rider or ReShade down the
  left, then choose where it comes from: mxb-mods, MXB Hub, the shop, or all three in one
  grid. Every card says which site it is from, who made it, and what it costs. Free mods say
  Free. Your purchases are still there, at the bottom of the left column.
- The app wears the mxbsecure look: the brand blue, black chrome, and rounded corners
  throughout. Every colorway but the default is untouched.
- Buttons, switches and sliders are upright and rounded. The switch is a pill, the slider has
  a round thumb, and the lean comes off everything except the logo.
- Headings, tabs, buttons and labels are set in Geist Mono, the brand's face. Buttons read as
  words rather than shouting in capitals. Frost's Studio keeps the face it had.
- New wordmark: MXB App, by mxbsecure. The icon is the brand's mark, a black rounded square
  with a white m, and it is the same one on the window, the installer and the favicon.
- A mod now looks the same wherever you open it, from Browse, the Library, the Shop or the
  Hub. Its name, its state and the one button you came for sit in a bar across the top that
  stays put while you read, the screenshot is bigger with the figures along its foot, and a
  fact with nothing in it is left out instead of shown blank. An installed track lists its
  layouts, and a bike lists the model swaps, liveries and sounds that came with it.

### Fixed
- Server cards now resolve MX Bikes Shop artwork from both decorated server titles and canonical
  round ids; Join buttons no longer show a play-arrow icon.
- Game Integration now asks for the game install folder during setup when it cannot be found,
  then enables itself without sending you away to Settings.
- The OEM bike pack now chooses an actual full-pack mirror instead of trying to install its
  information webpage.
- MediaFire folders containing several packaged mods now keep every file for pack review
  instead of silently installing only the first one.
- Rider kits using the standard `rider/<profile>/paints` package layout now install into the
  game's required `rider/riders/<profile>/paints` folder.
- Copy link on a failed install now copies the original download URL instead of the error text.

## 2026-09-21 — MXB Coach v0.1.19-beta.19 — Learn the scrub, know the corner

### Added
- Coach labels confidently measured corners with Lynds' six taught types: flat, smooth rut,
  hooked rut, rough rut, whooped sand turn, and smooth SX berm.
- When any valid lap calls for scrub coaching, its debrief now teaches the four-part technique
  one cue at a time in a compact carousel.

### Changed
- Coach now teaches a scrub from takeoff to touchdown, distinguishes it from a whip using the
  bike's recorded rotation, and keeps scrub coaching in the session debrief.
- The final debrief step fits its setup changes, bike-feel controls, and sag in one screen
  without the redundant Bike setup heading or an unnecessary scrollbar.

## 2026-09-20 — Frost's Studio v0.5.0 — Build it by asking

### Added
- **The Track AI can edit the track in front of it.** Ask it to make a named turn wider,
  reshape turn 9, or add another rut and it uses the track-edit protocol to make the change
  without replacing details you did not ask it to touch.
- **The Paint AI can place and adjust artwork on the bike.** Tell it to put a logo on the
  right fender, move it up, resize it, rotate it, change its opacity, hide it or clip it, and
  it applies that operation to the selected paint.
- Paint placement understands the connected regions of the bike model, including left and
  right sides and each part's position on the assembled bike. The same model-aware placement
  works across bikes instead of relying on KTM-only coordinates.

### Changed
- AI edit plans are checked before they touch a project. Invalid values are clamped, stale
  layer references are rejected, and failed track plans can be corrected and retried.
- Frost's Studio now uses the same dark, compact shell and visual language as MXB App and
  MXB Secure, with the Studio tools arranged across the top rail.

## 2026-09-19 — v0.17.6 — A sign-in link you can copy

### Fixed
- The Steam sign-in screen now shows the sign-in link itself, with a Copy link button. If your
  browser doesn't open on its own, sign in by pasting the link into it.

## 2026-09-19 — v0.17.5 — No extra window while you install

### Removed
- Viewing or installing a mod no longer opens its mxb-mods.com page beside the app.
- The Support mod creators setting is gone with it.

## 2026-09-18 — v0.17.4 — Stock tracks in the Library

### Added
- A new install gets a first run: the OEM bike pack, tracks, and rider gear. Follow one step
  and it collapses to a bar across the top. Anyone already riding never sees it.
- Stock tracks now appear in the Library. All fifteen, with names and artwork, on the Tracks
  tab. Click one to view it in 3D.
- Two buttons in the Library bar open your mods folder and your game folder.
- Installing a mod opens its mxb-mods.com page beside the app, so the creator keeps the ad
  revenue. Turn it off in Settings → Mods & downloads.

### Changed
- Settings is sorted by section. Paint sync, Mods & downloads and Secure content each have
  their own page.
- Ranked uses the Steam account you're signed in as.
- Servers sits first in the top row.
- About links to mxbsecure.com.

### Removed
- The Studio tab. Frost's Studio is its own app.

### Fixed
- Joining a server from the app starts the game straight away. Steam no longer sits on
  "Launching MX Bikes" with a question about the command line hidden behind it.
- The app now closes its session with the MX Bikes master server when it has finished
  reading the list, so later refreshes aren't turned away.
- Running a dedicated server on the same machine no longer stops the server browser from
  asking the master for the list.
- Stock tracks no longer borrow a picture or a link from a mod that happens to share their
  name. Forest is Forest, not somebody's Forest SX.
- Ranked says what it means when you haven't raced yet, instead of showing your GUID
  twice and nothing else.
- A track only has to be looked up once. What each one turned out to be is kept between
  runs, so the same track on another server, a refresh or a restart draws straight away.
- A track identified in the server panel now shows its picture in the list beside it, and
  on every other server running the same track.
- A server's track now links to its page on mxb-mods.com even when you already have the
  track installed, and is found by its address on the site rather than by search, so
  tracks like Fort Red come up with their picture instead of a stranger's mod.
- The server panel no longer puts a paint sync chip and a Not installed chip over the
  track photo.
- A bike can no longer be installed inside another bike.
- Long profile paths stay inside their panel in Settings → Game folder.
- Steam sign-in now gives you 30 minutes.

## 2026-09-18 — Frost's Studio v0.4.1 — Fixes and tidying

### Changed
- Fixes and tidying under the hood.

## 2026-09-18 — Frost's Studio v0.4.0 — Keep the replay you flew

### Added
- **Replay is a tab in Frost's Studio.** Fly a camera path in the game and the take is on
  disk when you come back, as an mp4 named for the track and the slot. No OBS, no scene to
  set up, nothing to remember to press — the mod says a shot has started and the Studio keeps
  it. The recording runs whether or not the Studio's window is even open.
- The Replay screen shows what is happening and what is missing: recording and for how long,
  or which piece is not there yet — no encoder, no mod, no game, nothing playing. Under it are
  your recordings, with the folder they are in, and the camera paths saved on this machine.
- **Record** and a hotkey (`Ctrl+Shift+R`) for the shots the mod does not announce. The
  hotkey works from inside the game, so starting one never costs an alt-tab.
- Quality, frame rate, encoder and where recordings are saved, in the same screen. The encoder
  is your graphics card's by default, which leaves the processor to the game it is recording.
- **Get ffmpeg**, for a machine that has none. It lands in the Studio's own folder, checked
  against the digest published with it; nothing is installed into Windows, and deleting the
  folder undoes all of it.
- The Studio can be opened straight onto a screen — `--view replay` — which is what
  **Open in Studio** on MXB App's Plugins page does.
- **Tracks near here**, in From a real place. Search the nearest town — which a gazetteer
  always knows — press it, and every motocross circuit within 40 km comes back off
  OpenStreetMap, nearest first, with how far away each one is. Pick yours and the plot is
  centred on it. Nobody has to read a latitude off a map for their local track any more.

### Changed
- **A paid plugin's panels open in Frost's Studio, not in MXB App.** Cutting a replay is the
  same errand as painting a bike or building a track, and none of it is managing mods. MXB App
  keeps the half that is its own — buying the licence, installing the bundle and updating it —
  and sends you to the window the panels are in. A plugin can still ask for a row in the
  manager (`"host": "manager"` in its manifest); saying nothing means the Studio, so the Replay
  Mod's existing bundle lands in the right place without a byte of it changing.
- Plugin licensing is shared rather than the manager's alone, so both apps check one licence,
  in one way, from one copy of the code.

### Fixed
- **Every hill in a supercross rhythm lane has a lip.** A jump's take-off is built as a curve
  at the foot and a straight run to the lip, and a lane of hills was getting that on its first
  crest only: the rest arrived flat, which is a wave. You cannot leave a wave, so you roll the
  crest, drop into the trough compressed and get fired off whatever the suspension gives back —
  which is the G-out and the trip to the moon. Measured on a stadium lap, the last metre into
  each lip now stands at 25–29° where it stood at 12–15° — the first hill, the one that always
  had its lip, is unchanged. A triple's far crest was the same shape and is fixed by the same
  change.
- **A tuff block is one colour again.** Each block was mapped across the whole texture, so
  every one of them wore the red half and the white half split down its middle, with the grime
  shaded along its top instead of its foot — a row of them read as popcorn rather than as a
  border. They now alternate red and white down the row, one colour a block, dirty at the
  bottom where they actually stand. They also stand *on* the ground now: a block was sat at
  the height under its own middle, and since the strip between two lanes is the flank of the
  mound a jump spills into, one end of every sixth block was up in the air — by a quarter of
  a metre at the worst. Each one is seated on the lowest ground its own footprint covers.
- **A track name the gazetteer has never heard of now finds the track.** Searching a real place
  asked OpenStreetMap's place index, which knows addresses rather than circuits, and a club's
  own name for its field is usually not in it — so the search said "try coordinates instead",
  which is not something anybody wants to go and look up. It now asks the map for a motocross
  circuit of that name before giving up, and says what to do next when there genuinely isn't
  one.

## 2026-09-18 — MXB Coach v0.1.18-beta.18 — A session reads itself out, and you can watch it back

### Added
- **Your own bike, in 3D, on the feel step.** The bike the session was ridden on, drawn from its
  own files, beside the question about how it felt — with the fork travel your lap actually used
  on it. It is loaded before you get there, so it is already on screen when you arrive.
- **Saying how the bike feels moves the part you mean.** Pick "the front is harsh" and the fork
  strokes, by the distance your own lap used. The shock squats, "slow to turn in" turns the
  bars, "nervous at speed" shakes them, and gearing spins the rear wheel — fast when it revs
  out, slow when it bogs.
- **Open a session and it tells you about itself.** Where it used to hand you a lap table and
  leave you to pick a lap and then a tab, a session now opens on a debrief: what you rode, what
  the lap was about, the sections that cost you the most with the lap drawn on the track and
  the one thing to change in each, and then how the bike felt. One thing per screen, Next and
  Back. Read on your best whole lap, because the mistakes on your best lap are the ones worth
  fixing.
- The lap table and the full five-tab review are both still there, one click further in, from
  **All laps** and **Full review** on any section.
- **Watch the corner back, on the track, on your own bike.** Every turn in the debrief now has
  two ways to look at it: the line from above, or what you actually did — your bike riding the
  real track, along the line you rode, with the terrain and scenery around it. It plays the
  corner through the way you rode it — the bars, both ends of the suspension by how much travel
  you used, how far it was leaned and pitched, the wheels turning at the speed you were doing —
  with your speed, gear, throttle and brake on the bike instead of in a paragraph, and how far
  ahead or behind your best lap was at the same point on the track.
- Your rider moves with it, where the game told the recorder what you were asking for with your
  body. Where it didn't, the bike moves and the body stays still, and the screen says why.
- The camera rides with you, close enough to watch, and leaves your zoom where you put it. Click
  anywhere on the track to jump there — inside the corner it moves the playhead, outside it
  takes you to the corner you pointed at. At the end it can stop, play round again, or run on
  to the next corner, whichever you pick.
- Every line on the map has a key now, so you can tell your line from the fast lap's, and the
  map travels to the corner you're on instead of leaving you to find it.
- The lap's suspension is shown on a bike. How much of each end's travel the lap used fills down
  the fork leg and along the shock, with a mark at the deepest it went, instead of two rows in a
  list. It sits on the Setup tab, above what the coach would change.

### Changed
- **Coach calls the line where it used to stay quiet.** A line call now carries the same weight
  as a gear call, so on a short sheet it holds its place instead of losing every time to the
  braking call in the same corner.
- MXB Coach has a home of its own: every version from now on is published at
  [Frostn1/mxb-coach](https://github.com/Frostn1/mxb-coach), with the download and what changed
  in it on the same page, instead of being mixed in with MXB App's. Nothing to do — the coach
  updates itself to the new place.
- **The lap's own tabs say what they hold.** Each tab carries a count for the lap you're on —
  what the lap was about, the corners worth your time, the notes on the track, the changes for
  the bike — so a clean lap says so on the tab instead of after five clicks. A line under them
  says what the tab you're on is for, and they run in the order you'd use them: the lap, the
  corners, the track they're on, the bike, and last what the coach shows you while you ride.
- The debrief fits the window. The step you are on scrolls on its own if it has to, so Next and
  Back stay where you left them instead of sitting at the bottom of a long page.

### Fixed
- The Steam sign-in gives you the time to sign in. The window was counted from the moment Coach
  asked for it rather than from when your browser reached Steam, so a password typed carefully or
  a Steam Guard code waited on could come back refused after Steam had already confirmed you.

## 2026-09-18 — v0.17.3 — The Servers tab is ready when you open it

### Added
- The Servers tab draws the list straight away — the one it had last time, with how old it is
  beside it — and replaces it with a fresh sweep as that lands. Only the rows that changed
  redraw, so a refresh no longer redraws the grid.
- A first-ever look at the tab starts from a list another rider's app read a minute ago,
  instead of waiting on a sweep with nothing on screen.
- The app keeps the list current for as long as it is open, MX Bikes running or not, and shares
  what it reads. The tab opens on a live list without being asked, and one left open follows
  servers filling and emptying on its own.
- A machine that can't read the master itself — no MX Bikes installed, or a build without the
  browser — now shows the pooled list every other app has been feeding, with how old it is
  beside it, instead of an error where the servers should be.

### Changed
- **Install & join** and every other Join start the game with the server already picked, even
  when the Servers tab has been open all evening.
- Press Join with the game already open and the app offers to close it and take you straight
  into the server, rather than leaving you to do both by hand.
- The Servers toolbar keeps its shape once the list lands. The filters sit together behind one
  **Filters** button on the left, the actions stay on the right, and the two you reach for
  rarely — registering your own server, and resetting the game's own browser — moved under the
  `...` menu.
- A server running a track you don't have says **Not installed** on the track's own line,
  rather than putting a warning sign over the picture.

## 2026-09-17 — MXB Coach v0.1.17-beta.17 — Coach says what it sees, and calls a corner by the same name twice

### Added
- **Coach tells you when you're over-jumping or casing a landing**, on its own terms rather
  than by comparing you with a faster lap. It reads the ground you land on, so it says it on a
  session ridden alone, and on a jump you go long over every single lap — which a comparison
  with yourself can never show. Where it says you're over-jumping it stops also telling you to
  land softer: the hit is the symptom, going long is the cause.
- **"You're coming in too fast."** Braking belongs before you turn in, so Coach measures the
  speed that's still coming off after the bike is committed, and says so when you pay for it by
  running wide, having to pick the bike up, or not getting to drive until past the middle.
  Dragging the brake through a rut is normal riding and doesn't trigger it.
- **"You're turning in too early"**, where the slowest point comes early and you're still
  leaned over with the throttle shut on the way out.
- **Roll off here** — a new in-game call, shown at the lip of a jump you're going long over,
  where you can still do something about it.

### Changed
- **Turn 5 is Turn 5 next week.** Corners, jumps and whoops are named once per track and keep
  those names, so a new personal best no longer renumbers everything. The in-game calls rotate
  against the right corner because of it, and every screen now agrees on what a section is
  called.

## 2026-09-17 — v0.17.2 — Steam sign-in takes your click

### Fixed
- The Steam sign-in card takes your click when a dialog opened behind it at launch. It looked
  normal and did nothing, which is why it kept coming back after the other sign-in fixes.

## Unreleased — Creator sign-ups, and the ban list on the site

### Changed
- **Signing yourself up as a creator is off.** mxbsecure is taking new creators by hand again:
  the sign-up button is replaced by a line saying so, and asking us is how you get in. Nothing
  changes for anyone already selling through it — same standing, same daily allowance, same
  dashboard — and the GUID lock is open to everyone as it always was. The reason is the ban
  list: a ban follows an install and the Steam login behind it, and while signing up was one
  click, coming back after one was also one click. It is a switch, so it can be opened again.
- **A banned Steam account is refused on the site even with no MXB App account behind it.** For
  a Steam copy the MX Bikes GUID *is* the Steam account written in hex, so the ban is recognised
  from the sign-in alone — deleting an account, or never having made one, is not a way round it.

## 2026-09-17 — v0.17.1 — Signing in with Steam works

A hotfix. v0.16.0 put a Steam sign-in in front of the whole lineup and the wall it
was meant to raise mostly never appeared — so people were told they had to sign in
and given no way to do it. Everything here is that, and the ways it went wrong for
the people who did reach it.

### Fixed
- "Sign in with Steam" is clickable when another window is open behind it. If the app had
  opened one of its own dialogs — the one asking about loose model-swap folders does it by
  itself, at launch, which is exactly when the wall goes up — that dialog switched off clicks
  everywhere except inside itself. The wall was drawn over the top of it, so what you got was a
  normal-looking button that did nothing at all when you pressed it.
- The "Sign in with Steam" wall now always appears when it is needed. It was announced by the
  app the moment the service answered — which on a cold start is usually before the window has
  finished loading, and an announcement nobody is listening for yet is simply lost. So the first
  launch after updating often showed no wall at all: you were told the update requires a Steam
  sign-in and given nothing to sign in with. The window now asks for the answer as soon as it is
  ready, instead of only waiting to be told.
- Signing in with Steam on a second PC works. Until now the sign-in wall would send you to
  Steam, Steam would confirm who you are, and the app would sit there for good: your Steam
  account was already spoken for by your other install, so the new one was refused an identity —
  and the wall only comes down for an install that has one. The same thing happened after a
  reinstall that lost its settings. Every install of yours now signs in, and they are all the
  same you: the same mods, the same bans, the same GUID.
- The "Sign in with Steam" button stays clickable. It used to grey out for the whole wait, so a
  sign-in that had already failed in the browser left you looking at a wall with one control on
  it that did nothing — for minutes, or for good if the service stopped answering mid-request.
  Now it goes quiet only while the browser is opening, and after that reads "Open Steam again"
  and starts you a fresh sign-in whenever you press it.
- The wall says what happened instead of waiting in silence. If the service can't be reached, it
  says so; if Steam never comes back, it says to check the browser tab that opened rather than
  leaving "Waiting for Steam to confirm it's you…" on screen with nothing behind it. It also
  waits the full ten minutes a sign-in is good for, so a Steam Guard prompt no longer outlasts
  it.
- Reloading the Steam tab after you'd already signed in said "Already linked — this Steam
  account is linked to another MXB App profile", which described a problem you didn't have. It
  now says the sign-in was already used.

## 2026-09-17 — Frost's Studio v0.3.0 — Make the track, and point at it on a photo

### Added
- Make the track, from the place you traced. The button sits beside Save lap: it saves the lap,
  turns the ground and the line into a track and builds it into your tracks folder, without
  leaving the panel. Until now a traced place was kept and could not be built.
- A photo you can point at, instead of a name you have to spell. Open the aerial photo from the
  coverage panel, click the middle of the circuit to move the cross there, drag the photo to
  look around, and zoom in and out. Searching "Ironman" gives nine places in five countries with
  the circuit seventh, and searching a town gives the town rather than the circuit a few
  kilometres outside it. The photo covers the United States, France and the Netherlands, which
  are the surveys the Studio is allowed to trace from, and it says so plainly anywhere else.
- A bar shows what a fetch is doing and how far it has got: getting the ground, drawing the
  ground shape, getting the aerial photo.

### Changed
- A real place is painted in the tones its own photo carries. Worked dirt, dry field, damp
  shaded ground and hardstanding each get their own surface, so a venue reads as the venue
  rather than as one colour across the whole site.
- Where two surfaces meet, the join follows the edge in the photo.
- A track's location line is the place again, short enough to read under its name and short
  enough that the game still lists the track. The survey, the licence and the credit that
  licence asks for travel inside the track itself, in place.txt.
- A fetch carries on while you go and look at a lap you traced earlier. The bar, the search
  results and the coverage report are all still there when you come back.
- Making the track from a place shows the same bar and the same list of what each step produced
  as any other track, and keeps building while you go off and trace the next one.

### Fixed
- A track built from a real place appears in the game's track list, alongside every other track
  the Studio builds.
- The ground of a track built from a real place is painted exactly where the aerial photo puts
  it, corner for corner.
- The instructions and the credit line under the tracing picture stay on screen. The toolbar
  above it is one row now and slides sideways when the window is small, instead of growing
  down the panel.
- A random supercross or SuperMotocross track opens instead of leaving the panel blank. A lap
  that laid a stretch of sand had nothing to show for it in the step list, which took the whole
  page with it. Sand reads and edits as a length of ground, which is what it is.
- Undo takes back what you last did on a traced lap, with Cmd-Z on a Mac and Ctrl-Z elsewhere,
  and Shift with it steps forward again. It takes back a moved point or a removed one, not only
  the last point added.
- Moving a point no longer leaves a new point underneath it.
- A place whose ground and picture come from the same survey is credited once rather than twice.

## Unreleased — MXB App, Frost's Studio and MXB Coach

### Added
- The app asks, rarely: **How's it going? Bad · Fine · Good** — one tap, on a small card in the
  corner. Answer "bad" and it asks what happened, with chips to pick from (crashed, too slow,
  hard to find things, something didn't work, something's missing) and a box you can type a line
  into if you want to. After the other answers it asks that only now and then, so it never turns
  into a form. Until now there was no way to tell a feature nobody uses from one nobody has
  mentioned, and no way at all to ask whether any of it was any good.
- The same card can carry a question about something new — "tried Race mode yet?" and its
  answers — which is written on the website rather than built into the app, so a question can be
  asked while it still matters instead of waiting for the next release to reach you.
- It is deliberately rare: nothing for the first three days after installing, nothing in the
  first five minutes of a session, at most one card a day whatever is being asked, and the
  standing question comes back only every few weeks. Close it three times in a row and it stops
  asking for half a year.
- Settings has a switch for it — Occasional questions — in all three apps. Turning anonymous
  counts off turns the questions off with them.
- What is sent is the same anonymous install id the counters use, the app, its version, your OS
  and which title is active, plus which answer you tapped. The one thing that travels as typed
  is the optional note, which the card says so plainly; it is capped, stripped of addresses,
  links and folder paths on arrival, and deleted months before the answer it came with.

## 2026-09-17 — MXB Coach v0.1.16-beta.16

### Fixed
- Coach finds and saves setups on tracks that have layouts. Those keep their setups a folder
  deeper than tracks that don't, and Coach was only looking at the shallower one — so on a
  layout track it found none of your setups and saved where the game doesn't look.
- A setup Coach builds from scratch carries the version the bike itself asks for. It always
  wrote the same one, which the game refuses on any bike that names a different one.
- A setup that came bundled with the bike is left alone rather than looked for in your profile.
- The live cues change as you ride. They were the same every lap and every session, for two
  reasons: the recorder read the sheet once when the session started and never looked again, and
  Coach only picked new calls while the Live cues panel was actually on screen — riding with the
  app on any other tab wrote nothing at all. The recorder now takes a newer sheet at the line,
  and Coach keeps the sheet following your laps wherever you are in the app.
- A call you have already heard gives up its place. It was only scored down, which still left it
  ahead of a smaller one, so on a short sheet the same calls came back forever. It now stands
  aside while there is anything else worth saying, and comes back only when there isn't.
- Corners are called corners. A jump on a curved piece of track — ordinary motocross — used to
  delete the turn completely: you got "Rhythm 2" where the corner is, and the braking zone
  before it came back as a "Straight". The jump now belongs to the corner, and its advice still
  fires there.
- Sweeping corners are found. Anything wider than a 45 m radius could never be a corner however
  far round it went, so long fast turns were read as straights. The limit is now about how far a
  corner turns rather than how tight it is.
- MXB Coach finds your tracks. It was looking for them in a folder that doesn't exist, so every
  track you have installed came back as "isn't in your mods" — which is why the 3D view showed
  ground built from your laps instead of the track you were riding. It has never worked.
- A setup MXB Coach saves is saved for the track you rode, and the game is set to load it there.
  If the setup you were on was one you keep for every track, the copy was kept the same way — and
  the game doesn't read which setup to load from there, so it went on loading your old one and
  every lap you read left another copy behind.
- The Save button waits for the next lap once it has written a setup, so pressing it twice no
  longer leaves you two copies of the same thing.
- After setting a setup, the coach reads the game's own choice back and says plainly when the
  game will still load something else, instead of telling you it worked.
- Reviewing your fastest lap gives you something. It was being held against a slower lap of
  yours, and a lap that is quicker everywhere has nothing to point at, so the review came back
  empty without saying why. It now tells you it is your fastest lap here and offers your ideal
  lap — your own best sections added up — in one click.
- A section with no tips under it says why: you lose no time there, so there is nothing to pick
  out.
- The line notes read your whole session. Going out, coming back in and going out again writes
  a recording each time, and the notes only ever looked at one of them — so a session with
  plenty of laps in it was judged on a handful. Comparing one line with another needs several
  laps through the same corner, and now it has them.
- Where there is nothing to say about your lines, the review says what was missing: too few
  whole laps in the session, or that you rode alone, since where the track will rut is read off
  the other riders' lines.

### Changed
- The "Line and track" notes are called out on the first page of the lap review, with a link
  through to the track view they sit on, instead of waiting on the last tab. Clicking one keeps
  you on the 3D view rather than moving you off it.
- "Your best ever here" says when the lap it picks is slower than the one you are looking at.

## 2026-09-17 — v0.16.0 — Crashes, and a lock to your Steam account

### Fixed
- The app tidies up your saved lap files while the game is closed. MX Bikes writes a few bytes of
  leftover memory into them after the bike's name, and those bytes have been linked to the game
  closing or hanging while a track loads. The app clears them and puts the original in your
  recycle bin. Your laps are untouched. The file and the repair were worked out by Thomas, the
  developer of MXBMRP3.

### Added and changed
- MX Bikes closing to desktop is finally something we can see. When the game goes down,
  FrostMod leaves a short report of where it happened, and the app sends that on its own. If
  a crash dump was written too, the app says so once and asks whether to send it. Nothing
  that size leaves your PC without you pressing the button.
- The whole lineup can be locked to a Steam sign-in. When turned on for the deployment, MXB App,
  Frost's Studio and MXB Coach each show a "Sign in with Steam" wall at startup and won't run
  until you've signed in once — one click, through Steam, and it remembers. It makes every
  account a confirmed identity, which is what keeps a ban from being walked around and a GUID from
  being anyone else's. Off unless the service turns it on, and it needs a Steam copy of the game.
- A ban now reaches every app, not just the one holding secured content: a banned install is
  refused across MXB App, Studio and Coach, and told the same mundane "this copy couldn't be
  verified" rather than the truth.
- Secured content that isn't available on this PC is now shown plainly, in Settings and in the
  prompt, without a reason attached to it.
- The security that was in MXB App now covers Studio and Coach the same way, from one shared
  place: the debugger guard, the startup gate and the Steam-link flow all live in the shared core
  so the three apps can't drift, and the release build already strips symbols, dissolves the call
  structure (fat LTO) and drops debug info for every one of them. The Windows builds are now
  UPX-packed on top of that.
- Your MX Bikes GUID is found automatically from your signed-in Steam account, the instant the
  app starts — no more waiting to be seen on a server for it to fill in. It's the same value the
  game and the leaderboards use, and it can't be set to someone else's: for a Steam copy the GUID
  is your Steam identity written in hex, confirmed by Steam sign-in, so the service derives it and
  ignores any other value. A non-Steam (Piboso) copy still enters its GUID as before.
- Riders banned for unlocking protected content and sharing it are refused across everything
  mxbsecure runs, not only the locking: the app itself will not open, and paint sync, voice,
  presence, the server queue, the server registry, the paid plugins and every key grant are all
  refused. The app checks at startup and, for a blocked install, shows a plain "this copy
  couldn't be verified" and closes — a blocked install stays blocked even offline. A ban follows
  the MX Bikes install rather than the account, so a second account, a new GUID or another Steam
  login on the same PC is refused with it, and protected files already unlocked there stop
  opening — the app deletes those keys on its next pass. Nobody else is affected in any way, and
  a ban can be lifted.
- The Servers tab in MXB App had the same fault: it read your installed tracks as missing, and
  offered to sell you tracks you already own.

## 2026-09-16 — MXB Coach v0.1.15-beta.15

### Added
- The lap review says whether you rode the high line or the low one through a corner — up on
  the bank or down in the rut — and which one the fast lap took.
- And which line you took over a jump. Tips about the line only ever worked on corners, so the
  one place where you take off decides where you land said nothing at all.

### Changed
- The 3D view shows your track whenever the track can be read, the same as MXB App does. It
  used to hide the track and draw the ground built from your laps instead whenever your laps
  didn't sit steadily enough above its terrain — which is most rutted tracks. The check now
  only decides how high to hang your lines over the ground, and says so if they might sit a
  little off.

## 2026-09-16 — Frost's Studio v0.2.0 — Tracks from real ground, and supercross

### Added
- Build a track from a real place. Type a track's name or its coordinates and Studio fetches
  the public laser survey of that ground, plus an aerial photo of the same patch to trace the
  lap on. It works out of the box in the United States, France, the Netherlands and England,
  and the French and Dutch surveys are half-metre, finer than the American one.
- The track now stands on that ground rather than beside it. The laser survey becomes the
  terrain the circuit is built into, so the banks, the fall of the site and the jumps that were
  sitting there the day it was flown all come through. Ironman Raceway is the first one built
  this way.
- Ground brought in from a survey keeps its steep places. Banks and ravine sides that the
  generator would have graded flat on a track of its own are left standing, because on a real
  site they are the thing that makes it that site.
- A track built from a real place says where it came from. The source, the licence, the dates it
  was flown and anything the person who traced the lap was unsure of are carried into the built
  track, so it is clear which year of a place you are riding.
- Studio tells you what has actually been surveyed before it downloads anything. These map
  services will happily stretch coarse data to look fine, so Studio asks first and says plainly
  when the best available is 10 metres and your jumps will not be in it.
- Bring your own ground. Any north-up GeoTIFF you downloaded from your own country's mapping
  service can be imported and used exactly like a fetched one, which is how the rest of the
  world gets in.
- Every place records where its ground came from, when it was flown and under what licence, and
  carries that through to the lap file. A venue rebuilt every year means a track built from a
  2017 survey is a 2017 snapshot, and now the file says so.
- A guide for building a track from a real place, in docs, written for riders rather than map
  people. Where the files go, how to find your coordinates, what good and bad survey data look
  like, what each resolution is actually good for, what to do when your country has no laser
  survey, and the credit each source asks for.
- Track Studio draws random tracks as MX, SX or SMX. SX is a short, flat stadium lap of
  parallel lanes and 180° turns with a 22-gate start, and SMX is a flatter, tighter outdoor lap.
  Writing a track from a brief follows the same switch.
- SX and SMX laps are built out of real sections now, lane by lane: rhythm lanes, a set of
  whoops, triples, doubles, tabletops, and a stretch of sand you can both see and feel. The lap
  finishes over a triple.
- A supercross track is built in a stadium, with a wall round the floor and tiered stands
  behind it. Or not: Venue in Track Studio puts the same lap out in the open air instead, in a
  field with the trees, the bank and the sponsor wall an outdoor round gets, and a fence round
  the site where the stadium wall would have stood.
- Choose what lines the lane borders in Track Studio: soft tuff blocks you ride through, solid
  ones you don't, a printed banner wall the way a stadium lane is lined, or nothing at all.
- SX and SMX laps carry as much as a real round does. A lane used to get one set of jumps and
  then a long run of flat ground to the next corner. Now the rest of the lane gets jumps too,
  so there is something to ride the whole way down it.
- How packed the lap is, in Track Studio: a slider from sparse to packed, sitting by default
  where a real round sits. It shows for SX and SMX, which are the ones it changes.
- Pick what a track looks like, apart from what it rides like. The ground buttons still set the
  ride, and a new Look row sets the paint: Soil, Sand, Grass, or Stadium for a supercross floor
  of dark trucked-in dirt with nothing growing beyond the lanes. Leave it on Ride and the look
  follows the ground, the way it always has.
- Use your own images for the ground. Four slots in Track Studio, under Look: the riding
  surface, the line, the ruts, and whatever lies beyond the track. Pick a picture off your own
  disk and the Studio copies it in, so the track still builds after you have moved or deleted
  the original. It says what is wrong with an image it cannot take.
- The ground comes back down between jumps. A row of hills used to sit on a shelf, so the dips
  never reached the ground either side and it rode as one long wave instead of a row of lips you
  pick a line through. Now each hill lands back at grade, and the hills stand as tall as the ones
  on a real round.
- Ask for a supercross in the brief. Write "a supercross round in a stadium" or "an SMX playoff
  round" and that is what you get, without touching the MX / SX / SMX switch first. Set the
  switch yourself and it still decides. The switch moves to whatever came back, so you can see
  which kind of track you were given.
- The supercross words in a brief reach the track. Say no whoops and the lap is built without a
  set; say sand and there is sand in it, rather than the one round in two that carries it. How
  packed you ask for still sets how much the lanes carry.

### Changed
- The Studio reports anonymous usage from the same fixed list of names as the app, for the same
  reason.

## 2026-09-16 — Code, testing, ideas

### Changed
- The Contributors list in Settings → Supporters now says what each person actually did. Code
  contributions, testing and ideas each get their own heading and mark, so a pull request that
  shipped reads as one and a suggestion that shipped reads as the other. Somebody who did two
  of them is credited under both, and anyone not sorted yet stays in the list as before.

## 2026-09-16 — MXB Coach v0.1.14-beta.14

### Added
- Coach keeps the recorder up to date by itself. Opening Settings puts the newest one in place
  if what you have is older or missing, so there is no more updating FrostMod in MXB App,
  closing it and coming back. Nothing had ever refreshed the recorder before, so whatever you
  installed the first time is what you kept — and a recorder older than the app it serves draws
  nothing and says nothing about why.
- Coach can find MX Bikes on its own. If it isn't where Coach looks, choose the folder in
  Settings instead of being sent to MXB App to set it there.

### Fixed
- The live cue and the blue trail appear in the game. Coach was writing them to a different
  folder from the one it writes the HUD settings to, so on any setup where those two folders
  differ the recorder never found them: the HUD switches worked while the cue and the trail
  showed nothing at all, with no message to say why.
- Turning on the blue trail turns the track map on with it. The recorder draws the trail inside
  the map, so with the map off the switch could never do anything — and the map starts off
  wherever MXBMRP3 is installed.
- The 3D view shows your actual track far more often. The check that decides whether a track's
  own terrain belongs to your laps was strict enough to refuse the tracks you most want to
  look at: the track file has none of the ruts cut into it over a session, and big jumps get
  rounded off when its terrain is read, both of which make your laps sit unevenly above it. It
  now allows for that, and still refuses a track that genuinely isn't the one you rode.
- MXB App and MXB Coach get on when they're both open. They share one settings file, and MXB
  App wrote it in place — so a read by Coach landing in that moment saw an empty file, forgot
  where the game was, and greyed out the buttons that needed it. It is written safely now.
- Coach keeps its own overlay shortcut when it can't reach MXB App. If the local link between
  the two never comes up — a firewall or antivirus blocking it is the usual cause — Coach used
  to hand the key over to an MXB App that wasn't taking it, and then say an older MXB App was
  running even when it was up to date. It now holds the key itself and says plainly that the
  two apps aren't linked.

### Changed
- The cues send themselves. There is no "Send to the game" button any more: Coach writes them
  when you open a lap, again whenever you change the level or how much coaching you want, and
  it keeps them following you as you ride. Changes reach the game the next time you go out.
- The lap notes name the line. "Take the fast line" said nothing you could act on; every note
  about a line now says inside or outside, at the corner — which one the other riders are on,
  which one paid on your own laps, and which one to move to when the busy one ruts.
- Where the other riders split into two lines through a corner, Coach says so: the two ruts,
  which side each is on, how far apart they are, how many riders are in each, and which one
  you are riding.
- While the track loads, the 3D view says so over the picture instead of in small print under
  it, and when it can't use the track at all it says that plainly, with the reason — how far
  your laps sat off its terrain, or how little of them landed on it. The ground built from your
  laps looks finished, so it was easy to take it for the real thing.

## 2026-09-15 — MXB Coach v0.1.13-beta.13

### Added
- Compare a lap with more than the session you're in. "Compare with" now offers your best ever
  lap on the track — whenever you set it, and on whichever bike, which it tells you — and your
  ideal lap, your own best sections across every session added up. You can also import another
  rider's recording, a trainer lap, and ride against that: the coach shows whose lap it is and
  which bike, and keeps imported laps apart from your own so they never count towards your bests.
- The lap you compare with is remembered for each track, and the live cues and the in-game HUD
  take it from there too, so the gap and the ghost are against the lap you picked.
- A numbered post stands on the 3D track where each tip happens, so a call like "the rear spins
  out of turn 2" is somewhere you can see, with a key for your line and the fast lap.
- The in-game HUD switches are on the review page too, under In game beside the live cues.
- Saving a setup now sets it as the one practice loads on that track, so it's on the bike when
  you go out. Close MX Bikes first and it happens on save; otherwise there's a Select button
  for when the game is closed. Your other setups, and your race and qualifying picks, are left
  alone.
- Move the live cue. Pick any of nine places on screen in the HUD panel, and the section line
  follows it.
- Choose who speaks the cues: a woman's voice or a man's.
- Two new things the recorder can draw: suspension bars for each end, with a mark when it
  bottoms, and a blue trail ahead of you on the map showing the line to take. Both start off.
- The newest settings say when your recorder is older than the FrostMod 0.24 they need.
- Coach counts anonymous usage the way the app and the Studio already do — which pages get
  opened, and how many sessions get reviewed. Same switch (Settings → General), same config, and
  the same nothing-about-you payload: no rider name, no paths, no session files. Coach never
  mints an identifier of its own, so a machine with only Coach on it counts nothing at all.
- On the game's default setup the coach now writes you a setup of your own, named after the
  track, instead of asking you to go and save one in the garage first. It starts from another
  setup you have for that bike where there is one, and from the bike's own settings where there
  isn't. Your own setups are never written over.
- The session list and the laps in an open session keep up with the recorder while you ride, so
  a lap you have just finished shows up without leaving the page and coming back. Both pages
  have a Refresh button too.
- Settings shows which recorder the game actually ran. It appears after you've started MX Bikes
  once with the recorder installed.
- Speak the cues and the in-game HUD say which recorder they need when yours is older than that.

### Changed
- The lap review is split into tabs — Lap, Sections, Setup, In game and Track — so each one is a
  short read instead of one long scroll. It opens on the tab you used last.
- "How does the bike feel?" is a bike now. Each thing you can say sits at the part it's about:
  the fork and front wheel, the shock and rear, the chassis, and the engine and gearbox.
- The setup card leads with the copy it would save and one line saying what that changes, then
  lists every change the coach found from your laps, grouped, with the reason under each.
- The live cues move on. Once you've sent them, the coach keeps them up to date as you ride: it
  drops what you've taken and calls what's costing you time now, instead of repeating the same
  lap's calls every lap.
- Cues say what to do and where: "Go inside here", "Stay wide", "Brake here". Line tips name the
  inside or the outside line in those words.
- A shift is only called where your gear is really costing you time on the exit, and it names
  the gear to be in rather than telling you to change earlier.
- The track map switch is a plain on/off that the game always obeys. With MXBMRP3 installed it
  says so, since that draws a map of its own.
- Where two tips want one setting opposite ways — sand wants a tooth more on the rear, the rev
  limiter a tooth less — the coach says so and leaves that setting to you, rather than listing
  it as a change it will make. Saving a setup now names the settings it changed.
- One session per event. Go out, come in and go out again, and it's all one session with every
  lap you rode: your best lap and your ideal lap count all of them, and each lap says which
  stint it came from.
- The HUD and the spoken cues are written where the recorder reads them, wherever your MX Bikes
  user folder is.

## 2026-09-15 — MXB Coach v0.1.12-beta.12

### Added
- In-game HUD: sending cues to the game now also sends what the recorder's HUD needs, your fast
  lap for the gap and the ghost on the map, and each section's name and tip. Needs the recorder
  from FrostMod 0.22 or newer.
- An in-game overlay. Press Ctrl+Shift+X in the game to see your last lap's tips, setup fixes,
  live cues and HUD settings without leaving it. Turn it on or pick another shortcut in Settings.
- The overlay can switch the recorder's HUD parts on and off: the live cue, section and tip, gap
  to your fast lap, sit or stand, the track map and the setup card.
- Live cues can be spoken. Turn on Speak the cues and set the volume. It needs the recorder from
  FrostMod 0.22 or newer.
- With MXB App running too, the two share one shortcut, and each overlay shows the other's tabs.

## 2026-09-17 — v0.17.0 — The server list, fixed at both ends

### Fixed
- A first go at MX Bikes' own Browse screen saying "connection timeout" after you leave a
  server. Leave one, go back to Browse, and the game sits there timing out on a master server
  that is answering everyone else, and nothing in the menus brings the list back. Reading the
  game's code, it leaves its connection to the master half-open when a session ends and then
  refuses to make a new one. FrostMod now spots that and closes it out for the game. This one
  is not proven yet: nobody has watched it clear a stuck browser, and your FrostMod log says
  what it did. There is a Fix in-game browser button on the Servers tab too.
- The overlay shortcut always belongs to someone. With no MX Bikes folder set, MXB App told
  MXB Coach it was holding the key for both and then never bound it, so the shortcut opened
  nothing in either app.
- "Is MX Bikes down" could say the servers were fine while they were down. When the master
  didn't answer and the app rebuilt the list from its own address book, it reported the list
  rather than the master — so every install with a warm book voted "working" through an outage
  it was itself routing around.

### Added and changed
- The 3D track view now shows the game's own tracks in full, with their ground, their markings,
  their scenery and their sky, the same as a track you downloaded. This covers the 3D view in
  MXB Coach too.
- With MXB Coach running, the overlay shows Coach's tabs next to yours and one shortcut opens
  both.
- When the server list won't load, the Servers tab now says whether it's MX Bikes' own servers
  or something at your end. The game answers a dead master server with "connection timeout" and
  nothing else — the same thing it says for a firewall or a router problem — so the app asks
  how many other apps failed the same fetch in the last ten minutes and leads with that.
- Check my connection, on that screen: it tests your internet, whether the master server's
  address resolves, whether outbound UDP is being blocked, and the server list itself, then says
  whose problem it is. The same numbers are public at mxbsecure.com/status.
- Add your server, on the Servers tab: puts a server on the shared book by hand, for one the
  game's own list never carries — a brand-new box, or a private league one. Anything the game
  does list is remembered on its own and needs none of this.
- A shared server book. The Servers tab already rebuilt its list by asking each server directly
  when the master wouldn't answer, but only from addresses you had already seen — so on a fresh
  install it had nothing to work from, which is exactly who an outage catches out. The app now
  seeds that book from a pooled one and adds what it sees, so the fallback is ready before the
  outage instead of after it.
- The app reports anonymous usage from a fixed list of names and nothing else. A plugin shares
  the app's window, and so could count whatever it liked under any name it liked — including
  filling the buffer with invented ones, which quietly stopped real counters being recorded
  until the next send.

## 2026-09-15 — v0.15.1 — Small fixes

### Changed
- Clearer wording in a few places, in all six languages.

## 2026-09-15 — Frost's Studio v0.1.10 — Track Studio asks you less

### Changed
- Random tracks come in Easy, Normal and Pro. Pro is what ARL was — the same big, rough, raced
  build, under a name that says what it is. A track you saved at that size still opens.
- The size now sits against the Random track button, because that is the button it changes.
  Next to the brief it looked like it shaped the track you were describing, which it never did.
- Writing a track no longer asks whether to write the whole lap or only its settings. Which one
  works is a fact about the model, not a preference: ours writes the whole lap, and a small or
  free model of your own is asked for the track's character while the app draws the lap itself.
  The app picks and gets on with it, and still tells you what the model chose when it went that
  second way.

### Removed
- The Base track button. Random track also hands you a finished track to ride and tweak, and a
  different one every time, so there were two buttons doing one job.

## 2026-09-15 — MXB Coach v0.1.11-beta.11

### Changed
- Other riders: the coach now finds you among them by your rider name, the one the game shows
  everyone. Two riders with the same name are told apart by where each bike is.

## 2026-09-15 — v0.15.0 — Install & join, and MXB Hub loads again

### Added
- Server tiles show the track's picture even when you don't have it, with a mark over it so
  you can tell at a glance.
- Install & join: on a server running a free track you don't have, one button installs it and
  joins. If the server is full, you're put in line instead.
- Tracks sold in the shop show their price on the tile, and the button opens the shop page.
- Settings → Supporters now has a Contributors list for the people who helped make the app
  better. Trystan34 is the first one on it, for ideas that shaped the app.

### Changed
- Feel presets now save how each control feels, like the throttle's dead zone, gain and
  smoothing, and put it back when you apply. Your buttons and axes stay as they are.
- The feel editor names controls the way the game does, like Throttle, Front brake and Lean.
- Tiles find your installed track even when its name is written a little differently, like
  Farm14 and Farm 14.

### Fixed
- MXB Hub's robot check can now be finished by hand. The app still answers it quietly in the
  background, and when that doesn't work it opens the store in a window so you can complete the
  check yourself. Before, the catalogue just never loaded.
- Opening MXB Hub no longer runs that check four times over. One refusal used to cost four
  goes, one after the other, and about two and a half minutes of waiting; now it's one.
- MXB Hub no longer sits on a grid of empty tiles when shop.mxb-hub.com stops answering
  altogether. It used to wait half an hour before giving up, with no message and no Retry.

## 2026-09-15 — MXB Coach v0.1.10-beta.10

### Added
- Other riders: the lap review now shows the rider just faster than you, the fastest in the
  session and, in a race, the rider ahead of you on track, with the sections where each one gains
  on you. Needs the recorder from FrostMod 0.21 or newer: update it in Settings.
- Where the track will wear: the lines view says where the other riders crowd through each
  corner, since that's where it ruts first, and whether the fast line stays smoother.

## 2026-09-15 — MXB Coach v0.1.9-beta.9

### Added
- Secured tracks: a track locked to your Steam account now opens in the coach, for the 3D view
  and the ground, the way it does in MXB App. Nobody else's does.
- Geometry: the coach can now change fork height, linkage rod, fork offset and swingarm length in
  your saved copy, reading which way each goes from the bike's own files. A front that sits low
  or pushes, or a rear that sits low, gets a geometry step after the suspension ones.
- How does the bike feel: tell the coach what you feel, like "the front bottoms out" or "it's
  nervous at speed". It checks that against your laps, says when they agree or say otherwise, and
  adds the fix to your saved copy.
- The ground: each section shows what it's ridden on, like hardpack, soft soil, sand or mud.
  A lap with a lot of sand, hardpack or mud gets setup changes for it. Works on locked tracks too.
- Sitting and standing: with the new recorder, the coach sees when you sit and stand, and tells
  you where the fast lap does it differently, like standing through the whoops or sitting into a
  turn. Needs the recorder from the next FrostMod.

### Changed
- Hard landings and fighting the bars are now judged against your own session on that bike, so a
  heavy bike or a light 85 gets the same fair call as the 250 the coach was tuned on.

## 2026-09-15 — MXB Coach v0.1.8-beta.8

### Added
- Live cues: short calls on screen while you ride, like "Brake", "Gas", "Shift down" or
  "Stand up", a moment before each spot, from where your lap loses time to your fastest.
  Pick your level, from new to pro, and how much coaching you want, then send them to the game
  from any lap review. They show only in practice sessions on that track and bike. Needs the
  recorder from FrostMod 0.19 or newer: update it in Settings.

## 2026-09-15 — MXB Coach v0.1.7-beta.7

### Added
- Hold more throttle: when you use less gas than the fast lap out of a corner and the rear never
  slips, the coach tells you the grip is there to use.
- Your real sag: stop for 2 seconds in neutral with you on the bike, and the coach measures your
  sag from that moment. It says how many millimetres of preload to change, or the spring when
  preload can't go that far, and can make the change in your saved copy.
- Tyre pressure: the coach checks your pressures against what each tyre is made for, and can put
  them back in your saved copy.
- Tips on the map: the numbered tips now show on the track map where each one happens.
- Did the fix work: each session shows every setup you've ridden on that track and bike, the
  coach's copies included, with the best lap and the average of your best three on each.
- Corners that set each other up are judged together. When the quicker line through one corner
  leaves you badly placed for the next, the coach says which pair of lines is quicker over both.
- A second line: when another line through a corner is nearly as quick, the coach tells you to
  keep it for passing, or for when your line cuts up. When a corner ruts, it points you to the
  other line you've ridden there.

### Changed
- Lean the bike more now says when the front isn't sliding, so you know the grip is there.

## 2026-09-15 — Frost's Studio v0.1.9 — Your own AI model for tracks

### Added
- Write tracks with your own AI model. Pick Groq, OpenRouter, OpenAI, Ollama or Anthropic in
  Settings and paste a key. The key stays on your computer.
- A Settings only mode for writing tracks: the model picks the kind of track and the Studio
  draws the lap. It works with free models and usually takes under a minute.

### Changed
- In Track Studio, press Esc, click the step again or use "← whole lap" to go back from a step
  to the whole track's settings.

## 2026-09-15 — Frost's Studio v0.1.8 — Easy and ARL random tracks

### Added
- Random track comes in three sizes: Easy, Normal and ARL. Easy has smaller jumps and shallower
  ruts, for learning. ARL has the bigger jumps and rougher ground of a raced pro track. Pick the
  size next to the Random track button.

## 2026-09-15 — Frost's Studio v0.1.7 — Save your tracks

### Added
- Save a track you're working on in Track Studio and open it later to carry on. Save is in the
  bottom bar (Ctrl+S), and Open track… is on the start screen.
- Closing Studio with an unsaved track asks first, the same as the Designer does.
- New Frost's Studio versions are posted in the Discord, in #studio-releases.

### Changed
- Tabletops on generated tracks are wide, rounded mounds. The bigger the jump, the further its
  dirt runs out either side, so its sides slope into the ground.

## 2026-09-15 — MXB Coach v0.1.6-beta.6

### Added
- Hard landings: the coach tells you when a landing hits much harder than the fast lap's, and
  how to soak it up.
- A sliding front: when the bike leans more than it turns, the coach says the front is washing
  out in that corner and what to change in your riding.
- Relax on the bars: when you push much harder on the bars into a corner than the fast lap.
- New setup tips, each with the changes to make: the fork diving under braking, the rear
  squatting on the gas, the shock kicking off jump faces, the suspension packing down in
  whoops, the bike running nose-high or nose-down, and the front washing out in corner after
  corner.

### Changed
- When the shock bottoms slowly, under braking or in turns, the fix now firms up its
  low-speed compression rather than the high-speed.
- Rebound changes read as slower or faster, and preload as more or less.
## 2026-09-15 — MXB Coach v0.1.5-beta.5

### Added
- The coach can change your setup for you. Under each setup tip it lists what to change, in
  the order to try it, with your setting now and the new one, like the fork spring from
  6.1 to 6.3 N/mm or the rear sprocket from 52 to 51 teeth.
- Save as a new setup: one button saves those changes as a copy next to the setup you rode,
  ready to pick in the garage. Your own setup is never changed. Ride that copy and save again,
  and the next one is numbered, (coach 2), (coach 3), with the changes adding up.

### Changed
- Suspension tips now come separately for the fork and the shock, each with its own changes.

## 2026-09-15 — v0.14.6 — The app updates itself

### Added
- The app updates itself. New versions install when you open the app, or once it has sat
  unused for ten minutes, and never while MX Bikes is running. If the app was in the tray, it
  goes back there. Turn it off in Settings with "Install updates automatically".
- A setting to close the game when your turn in a server line comes, so the app can start it
  straight into the server. It's off by default and lives in Settings, General.

### Changed
- You no longer need an invite code to sign in with Steam or unlock mxbsecure content you own.

## 2026-09-14 — v0.14.5 — Server tiles are back

### Added
- The server browser has its tile view back. Each server shows as a picture of its track with
  the rider count, ping and a Join button. Switch between tiles and the list at the top; the app
  remembers which you picked. Track pictures load in one go and show straight away when you come
  back to the tab.

## 2026-09-15 — MXB Coach v0.1.4-beta.4

### Added
- An overall summary at the top of every lap review: the kinds of mistakes that cost you most,
  where they happened, and the one thing to change.
- A bike setup card with advice on suspension, gearing, shifting and swingarm length: bottoming
  out, the rev limiter, bogging out of corners, short-shifting and the front lifting on exits.
- Review any lap on its own, without a faster lap to compare with. Useful for your first laps
  on a track, or a lap that had a crash.
- Compare a lap with any other lap on the same track, not only your fastest.
- The 3D view shows the track the way MXB App does, with its scenery and ground, and your lines
  on it. GUID-locked tracks open too. When a track can't be shown, the coach says why and draws
  the ground from your laps.
- Open buttons in Settings for the game folder, the recorder and your session files.

### Changed
- The coach has a new look to match mxbsecure.com: black, one blue, Geist Mono headings and
  rounded controls.
- The lap review shows the track, session and bike it's about, and has two separate switches:
  this lap or all laps, and 2D or 3D.
- Each section now leads with the tip that matters most, with the rest under More details.
- Laps that can't be compared say why, for example an out lap, and a crash no longer stops a
  lap from being compared.

### Fixed
- Rhythm sections and double jumps no longer give tips that contradict each other or repeat.
  If you take them in a different number of jumps than the fast lap, the coach says that instead.

## 2026-09-15 — MXB Coach v0.1.3-beta.3

### Added
- The track itself under your lines. The map and a new 3D view show the real terrain when the
  track is installed, or ground built from your own laps when it isn't or it's locked.
- See every lap's line at once, fastest in green to slowest in red, and notes on how your riding
  and the track changed: which line through a corner was quicker, and where the track is cutting
  up as ruts form.
- MXB Coach updates itself. It checks for new versions and offers to update and restart, and
  you can choose between beta and stable versions in Settings.

## 2026-09-14 — MXB Coach v0.1.0-beta.2

### Added
- Suspension tips. The coach tells you when the fork or shock bottoms out on a landing or in the
  braking bumps, and once a lap it says whether your suspension bottoms again and again or never
  uses its travel, with what to change in the setup.
- New tips for the front wheel lifting on the exit, the rear lifting under braking, a locked rear
  wheel and holding the throttle open in the air.

### Changed
- The lap review is easier to read. The section you pick glows on the track map with its name and
  time, a bar across the lap replaces the long list of sections, and the charts zoom to that
  section: your speed against the fast lap, your brake and gas next to theirs, and the time you
  lose there. Numbered marks on the charts match the numbered tips.

### Fixed
- A whip no longer counts as landing crooked.

## 2026-09-14 — v0.14.4 — Wait in line

### Added
- **Wait in line** for a full server. Click it in the server browser and the app holds your
  place, watches the server, and starts the game straight into it when a slot opens. If the
  game is already open, it tells you it's your turn so you can join from the game. Your place
  shows in the top bar on every tab. Only riders using MXB App are in the line.

## 2026-09-14 — MXB Coach v0.1.0-beta.1

### Added
- MXB Coach, a new app that helps you find lap time. It records your laps in MX Bikes, compares
  each one with your fastest, and tells you corner by corner what to change: brake later or
  harder, carry more speed, lean more, pick a different line, get on the gas sooner, scrub a jump
  or stop landing short. It also shows your ideal lap from your best sections.

## 2026-09-14 — v0.14.3 — Secured content restores itself

### Added
- Secured mods that won't unlock now tell you why. If you have one in your mods and aren't signed
  in with Steam, the app says so and signs you in from the notice. If you haven't enrolled yet, it
  takes you to Settings to do that first. The Unlock button in the Library offers Steam sign-in
  too.
- Your secured content survives a spring clean. The key file that sits next to a protected track
  is the easiest thing in your mods folder to delete by accident — and without it the track
  quietly stops showing up in game. The app now keeps its own copy of every key it unlocks, and
  puts the file back by itself the next time it looks: when the game starts, when you open the
  Library, or when you open Settings. No internet, no re-download, nothing to click.
- **Restore keys** in Settings, under secured content. Puts back everything that has gone
  missing in one pass and tells you what it fixed. A key the app doesn't have a copy of (a new
  PC, a fresh install) is simply fetched again — free, as long as you're online and signed in;
  you own the content, not the file.
- Frost's Studio sends the same anonymous usage counts as the MXB App, under the same switch in
  Settings → General. Each report says which app sent it, so the two are counted apart.

### Changed
- The Servers tab lists the live MX Bikes servers on Windows.
- Release posts in Discord now come from mxbsecure, in the mxbsecure black.

## 2026-09-14 — Frost's Studio v0.1.6

### Added
- Undo in the track creator. Ctrl+Z steps back through any edit — moving a jump, changing a
  corner, dragging the elevation curve — and Ctrl+Shift+Z or Ctrl+Y steps forward again. A drag
  is one step, so taking one back doesn't mean hammering the key. Loading another track starts a
  fresh history.
- Choose which jump the lap finishes over. Select a table or a double and turn on Finish line: it
  stays the finish wherever you move it and whatever size it is. Only one jump can be the finish,
  so naming one clears the last. Leave it off and the tallest jump on the start straight is used,
  exactly as before.

### Changed
- A track with problems can be built. Problems that only mean the track is unlike a published one
  — a jump taller than usual, whoops further apart, a berm on a straight — now ask before
  building, and list what they are, instead of greying out the button. Only a lap that cannot be
  built at all still stops you. The 3D preview follows the same rule, so you can look at whatever
  it is complaining about and decide for yourself.

## 2026-09-14 — Frost's Studio v0.1.5

### Fixed
- Adding a part in the track creator now lands it where you're working and keeps it selected — the
  same way adding a corner does — instead of dropping it in a gap somewhere in the middle of the
  list where it's easy to miss. Moving or dragging a part also keeps it selected as the row order
  updates, so the list no longer feels like it's shuffling out from under you.

### Removed
- The Paints tab. The Designer editor does the same job, so it's gone from the sidebar.

## 2026-09-14 — Frost's Studio v0.1.4

### Changed
- Frost's Studio now has its own title bar instead of the default Windows one — a compact File
  menu and window buttons on a frameless window, matching the app's look. All the File shortcuts
  (Ctrl+N/O/S/E, and the rest) keep working; macOS keeps its usual menu bar.

## 2026-09-14 — Frost's Studio v0.1.3

### Added
- Dark mode. Pick Light, Dark or System under Settings → Theme. Light stays the default, since
  it's the best ground for judging colour.
- Export a painting proxy of any model from the Editor: a bike, a helmet, boots, or a single part
  like a bar pad or a seat picked from a file. It's a light stand-in with the model's real UV
  layout, as a `.glb` to drag into Blender and an `.obj`, plus a template and a layered PSD for
  each sheet. Paint on it and the paint lines up on the real model, while the model itself stays
  with its creator. You can choose to include the model's own shading as a reference layer.

### Changed
- The "Designer editor" tab is now just "Editor".

### Fixed
- Helmets in the 3D preview sit cleanly over the rider's head, with no skin showing through at
  the visor, the goggles or the chin.
- The "What are you painting?" picker shows Helmet, Goggles, Boots, Protection and Gloves in full
  when it opens from the paint bar.

### Removed
- The GUID Lock tab. Diagnose still shows which GUID a file is locked to.

## 2026-09-14 — Frost's Studio v0.1.2

### Removed
- Frost's Studio no longer has an MXB Secure tab. Creators lock mxbsecure files on mxbsecure.com,
  where the buyer list lives too.

## 2026-09-14 — v0.14.2 — Secured content, end to end

### Added
- Secured (`.mxbsecure`) files now show in the Library like any other mod — as their real type
  (track, bike, paint, gear), with a badge showing whether they're unlocked or still locked. An
  unlocked bike, paint or gear model opens in the 3D viewer too: it's decrypted **only in memory**
  to render on screen, so the protected source files are never written anywhere they could be copied.
- Unlock purchased secured content — tracks, bike paints, gear or bikes — from Settings → General:
  pick the `.mxbsecure` file, and it's tied to your account on your machine, then appears in the
  game offline. A file that doesn't match what you bought (a stale or wrong copy) is turned away
  clearly instead of unlocking and then failing to load.
- Sign in with Steam from Settings → General, linking your account so you can unlock content you own.
- Settings → General lists the secured files it found and each one's status, with its store name,
  so a locked file you can't see in-game isn't a mystery. It finds files anywhere under your mods
  folder (a `mxbsecure` sub-folder of your own included), and each locked one shows a short reason.

### Changed
- Presets and Manage open on the profile you were last playing, instead of whichever
  profile happened to sort first. "Save current" then captures the profile you were
  actually tuning.
- Locked tracks show in the track list however you start the game — from the app or from Steam —
  once secured content is on.
- Content you own unlocks on its own — no experimental setting to turn on. Install a `.mxbsecure`
  file and, once you're signed in, it unlocks in the background at the moments that matter: right
  after you sign in, when you open the Library, and when the game launches — so a track you just
  bought is playable without restarting. A file you don't own is left alone, not retried endlessly.
- A secured file you own but haven't pulled down yet reads "Ready to unlock" rather than a
  misleading "Unlocking…", and a locked file's details offer an Unlock button instead of a
  dead-end "its name can't be read" message.
- Reading a secured file's status is lighter — the app reads only the header and streams the hash
  instead of loading the whole file, so large secured content doesn't sit in memory or stutter a
  synced mods folder.
- Signing in with Steam is easier to spot — a coloured dot shows whether you're signed in, an
  unlock offers a one-tap sign-in, and the sign-in opens on a short mxbsecure page before handing
  you to Steam and back, so it looks like ours from start to finish.
- Secured files have a tidier name: locking a track writes `Northgate.mxbsecure` (with its key
  `Northgate.mxbsecurekey`) instead of the longer `Northgate.pkz.mxbsecure`. Files you already have
  keep working.
- Secured content is harder to pull apart, and its key is tied more tightly to your PC. If a key
  needs refreshing, the app does it for you the next time you unlock. The app and Frost Studio are
  further hardened against tampering.
- Your library refreshes in place the moment the mods folder changes, keeping your scroll position
  instead of jumping back to the top.
- The app is called MXB App again, with its MXB mark back. Installing this version swaps the
  Frost's Mod Manager install for MXB App; your settings, mods and Launch at startup choice carry over.
- The app and Steam sign-in now go through api.mxbsecure.com.
- When Windows blocks a preset from changing `profile.ini`, the error says how to allow the app and
  has a button that opens Windows Security.

### Fixed
- Updating the app also updates the helper that opens locked tracks.

## 2026-09-14 — Frost's Studio v0.1.1

### Added
- Frost's Studio tells you when a new version is out and updates itself in one click.

### Fixed
- The window's close button closes Frost's Studio.

### Changed
- Protecting a track packs it for distribution and gives you an asset id and content key to
  register with the store. Buyers unlock it by signing in once on their own machine, where the
  key stays tied and works offline.
- Generated tracks are rougher, closer to an ARL track, and have a roughness setting to go
  further.
- Doubles, triples and singles have steeper take-offs and real gaps you have to jump.
  Tabletop faces are steeper too.
- Triples are a little smaller, every jump lands with room before the next turn, and singles
  come before a turn instead of straight out of one.
- Wave sections are a normal size, and the back of a double's take-off and the front of its
  landing are slopes, not walls.
- Long straights bend into sweepers, and sweepers that had nothing on them carry rollers.
- The track sits at ground level, with the land sloping gently down to it.
- Ruts lead into corners up the approach and bend into the turn. Ruts on jump faces are
  fainter, run through the lip and follow the lanes out of the corner before.
- Braking bumps stay off the banks and floors of ruts, and tyre marks are bolder and follow
  the ruts.
- Arches stand on both legs across straight track. Banners, flags and other venue pieces sit
  on the ground just outside the track edge.
- The in-game map shows the ground from above, with the track's edges, the finish line, the
  start gate and arrows for the direction of travel.
- The picture beside a generated track's name is a close-up of its biggest jump, with the
  track's name across the top.
- On the ARL build most jumps grow taller and longer, up to 4 m, and doubles get longer
  gaps. Small bumps in the way make room for them.
- The ARL build has ruts up jump faces and off landings, more and bigger braking bumps that
  start further out from corners, and lone bumps all over the lap.
- Generated tracks are stamped with the Frost algorithm version (now 0.31.2) in
  `frost-algorithm.ini`, replacing `generator.ini`.
- Riders spawn in the paddock, five bikes to a team, instead of beside the track.
- The pit road is worn into the ground, runs from the paddock gate to the start gates and
  never crosses the track.
- Each team in the paddock has a whole rig (cab, trailer and awning) and a pop-up in its
  colour.
- Fewer yellow turn markers, spaced further apart, only on the inside of tight corners.
- Fewer singles, never bunched together, and rollers tall enough to ride, so chicanes and
  bare stretches have something on them. On the ARL build singles grow taller, not into
  tables.
- Generated laps have no long stretches or big chicanes: corners come at most about 55 m
  apart, and the start straight runs straight into turn one.
- Every real corner wears ruts, the wide ones on the way to the finish too.
- On the ARL build the ruts change character down the lap instead of one stripe pattern
  everywhere, braking bumps keep a gap in each set, and loose bumps sit where the braking
  starts rather than on top of it. Triples, tabletops and doubles are a size a 250 can clear.
- Side singles slope down into the other half of the track instead of standing as a wall.
- Banner arches stand whole across the track, legs and printed header.
- Banners stand just behind the stakes along the track edge, and the stray line of stakes
  out in the field is gone.
- More hay bales, in rows on the outside of corners and at landings where you can see them.
- The yellow turn markers face the way riders come into the turn.
- Paddock trucks sit level on the ground.
- Track builds can come sealed with Frost Studio's GUID lock; an all-zero GUID locks a track
  for everyone.
- Generated tracks hold up to a long race with track deformation on: 35 cm of soft soil over
  the whole track, as ARL's own tracks carry, on a soil bed so it never digs to hardpack.

## 2026-09-13 — v0.14.1 — Shortcuts under both names

### Fixed
- Updating from inside the app keeps Frost's Mod Manager in the Start menu and on the desktop.
  Searching Windows for MXB App still finds it.

## 2026-09-12 — v0.14.0 — A new name, and a Studio of its own

### Added
- Beta updates in Settings → About. Turn it on to get test builds in the app before the full
  release.
- Sharing a track, files, a preset bundle or your logs — and installing one from a share
  code — shows a progress bar with about how long is left. The upload bar moves steadily
  instead of a part at a time.
- Generated tracks have goggle tear-offs dropped in the corners, the way riders leave them on
  a raced track.
- A Game view switch in the 3D track view draws the ground the way the game does: its
  own sun and ambient light, relief from the track's normal maps, true height and no extra
  shading.

### Changed
- Fewer yellow turn markers, further apart, only on the inside of the tightest corners.
- Straights that carried only a gentle grade get rollers and small singles, and step-ups
  are shorter and taller.
- Generated tracks have a fenced paddock with a team area for each bike brand, a dirt road
  to the pit lane, and the big sponsor wall behind the start gates.
- The start straight is fenced off from the track up to where it joins, so the way to go is
  clear.
- Jumps on generated tracks are taller, and only some jumps have a dip before the face.
- Braking bumps run the full width of the track, longer and each a different size.
- Wave sections are rarer and longer, and each wave is a different length and height.
- Empty stretches and chicanes carry rollers and small singles.
- The rough (ARL) build has shallow ruts down its straights you can see.
- Banners hug the track edge, arches stand over the course and its jumps, and parked
  cars sit in tidy lots.
- The yellow foam turn markers stand on the inside of corners, and haybales sit on the
  outside of corners and at jump landings.
- Generated tracks have a proper pit area: trucks parked in a row behind the pit lane and a
  stand at every spot riders start from.
- Arches and big groups of venue pieces show up in the game again.
- Haybales line the inside of corners and jump landings instead of sitting in the trees.
- The yellow edge stakes run one to a spot down both sides of the track.
- Jumps on generated tracks point where you land: a straight line off the lip lands on the
  track, even where the lap bends under the jump.
- The in-game track map shows the pit area and the bigger jumps.
- Braking bumps roll across the ruts, floor and walls together, instead of standing between
  them.
- Long straights on generated tracks become real chicanes you turn through.
- Jumps can land close to a turn again, which keeps more of them on the lap.
- The rough (ARL) build has bumps everywhere, shallow packed ruts down the straights, and
  taller, longer jumps.
- Small trees and venue pieces on generated tracks stand on the ground instead of floating.
- Arches find a place again on laps with rollers on their sweepers.
- The rough build of a track has more bumps, closer together, not only bigger ones.
- Triples are a little smaller, and every jump lands with room before the next turn.
- Only about half the jumps on a generated track carry ruts up their faces.
- Singles on generated tracks come before a turn, not straight out of one.
- Long sweepers that had nothing on them carry rollers, and bent straights sweep rather
  than twist.
- Ruts on jump faces are fainter and thinner, and follow the lanes coming out of the corner
  before, so the jump can be closed along a rut.
- The ground beside a generated track slopes gently down to it instead of leaving the track
  in a trench.
- Long straights on generated tracks are broken into sweeping bends, so none runs much past
  50 m.
- Wave sections are a normal size, with a small wave to flow in and one to flow out.
- The back of a double's take-off and the front of its landing are slopes, not walls.
- Braking bumps stay off the banks of ruts as well as their floors.
- Generated tracks have a roughness setting; a rougher build sits near an ARL track.
- The picture beside a generated track's name is a close-up of its biggest jump, with the
  trees, vehicles and banners around it and the track's name across the top.
- Banners, boards and flags on generated tracks never stand on the track or the start
  straight. Arches span the track on straight ground, standing on their own legs, with
  nothing hanging low over the riding line.
- Doubles and triples on generated tracks keep their gaps and dips, instead of filling in
  and riding like tabletops.
- Tabletop faces on generated tracks are steeper, so they lift you.
- Generated tracks are rougher, closer to ARL tracks: more braking bumps into corners,
  more drive-out chop, and rolling bumps down the straights.
- The in-game map of a generated track shows the ground from above, with the track's edges,
  the finish line, the start gate and arrows for the direction of travel.
- Doubles, triples and singles on generated tracks have steeper take-offs and wider gaps, so
  they throw you and have to be jumped. Tabletops keep their long, gentle faces.
- Banners, flags and other venue pieces on generated tracks sit on the ground, following it,
  instead of keeping the slope of the track they came from.
- Arches over the track stand on both legs.
- Every rut in a corner leads in up the approach, all of them as deep as each other.
- Jump take-off faces are a little steeper, to allow for the ruts cut through the lip.
- Ruts leading into a corner bend smoothly into its grooves, and more of them lead in.
- Ruts on a jump face run on through the lip instead of stopping just short of it.
- Arches and gantries on generated tracks stand across the track on straights, like on a
  real venue, and the rest of the venue's structures stand beside it.
- Every rut in a corner now leads in up the approach, lined up with its groove in the turn.
  Straights carry a few light ruts across the width instead of one dark groove.
- Generated tracks sit at ground level: the land rises to meet the track rather than the track
  standing on a bank.
- Straights have singles on one side of the track, so you can jump or go round.
- Tyre marks are bolder and follow the ruts.
- Banners and edge netting stand just outside the track edge, following it.
- Generated tracks have bigger jumps with longer, smoother faces and longer landings.
- The main lines through each corner are darker and damp, with a wet shine, so you can see
  which ruts everyone uses. The other ruts keep their colour. The used ruts are deeper, with
  rounded floors.
- Tyre marks on generated tracks are finer and softer, printed along the grooves instead of
  drawn as sharp lines.
- The track map in the game's track info points the right way.
- The start straight is shorter and funnels into a tight first turn you have to brake for,
  with ruts, braking bumps and worn dirt the whole way like the rest of the track.
- Generated tracks use real objects only: trees from published tracks, and Indiana's own
  start/finish arch, edge stakes and barrier in place of the drawn ones.
- The finish line and its arch stand at the top of the finish jump's take-off, high enough to
  jump under, and the arch reads FINISH in white on black and gold.
- Braking bumps come one or two at a time and are longer, with ground between them.
- Corners carry more ruts, across to the outside of the turn, not only on the inside line.
- Jumps come in more kinds: singles, doubles, triples, a table with a single after it, wave
  sections and step-downs, and the lap climbs and drops along its straights.
- Generated tracks no longer have large patches of dark shadow.
- Shared tracks, paints, preset bundles and logs are hosted on filebin.net. A share code
  downloads for 6 days after it is made.
- The 3D track view draws the ground at its true height and in the game's own light and
  colours, so jumps look the size they ride. Game view only leaves out the darkened hollows.
- Generated tracks are lit like published ones: a lower sun and softer light, so ruts, bumps
  and jump faces show their shape in game instead of washing out.
- Sharing files, a full preset bundle or your logs shows a progress bar while it uploads,
  counting the parts sent so far.
- Bikes in the 3D viewer catch a soft reflection, so exhausts and other metal parts look like
  metal instead of near-black, and the plastics show their true colour.
- The 3D viewer redraws a bike or track when its files change on disk, and new paints show up
  in the paint list without reopening it.
- Tight corners on generated tracks carry a comb of ruts, one for each line riders take,
  with a ridge between each. They vary in width, some start part way through the turn, and
  one can run into the rut outside it or split in two, the way a ridden corner does.
- Braking bumps come in sets of rolling waves on the way into corners, big enough to feel, to
  one side or the other, never inside a rut, with darker packed soil on their back faces.
- Generated tracks have a backdrop: a wooded bank rising beyond the edge of the site, a
  thicker wood behind the track, fewer lone trees beside it, and more poles and banners at
  the distance published tracks place them.
- New track layouts always leave room beside the opening straight for the start, so the
  starting gate never stands on another part of the lap.
- Scenery lifted from a published track keeps each part's own texture: trucks, vans, trees
  and the watch tower show their real colours, tree leaves are see-through around the edges,
  and banner boards with scrambled textures are left out. Pines are green from the trunk up.
- Scenery in the Studio's 3D view shows each object's own texture, on published and
  generated tracks alike.
- Jumps on generated tracks are smaller than before, about 70% of their old height, with longer, gentler faces and clear ground in front of them to build speed. The
  finish jump keeps its full height, with a long deck and a long, gentle face.
- Jump faces curve up from the ground and run straight to the lip, meeting the deck flush.
- Jump faces carry wide, spread-out tyre scuffs instead of thin grooves down the middle.
- Generated tracks paint a darker dirt on the track only, with dark tyre lines and rut
  floors showing through it, so the ruts are easy to see. The rest of the site is dark soil,
  dry patches and grass.
- The dirt and grass on generated tracks use the relief maps of a published track and are
  sharper up close.
- The riding surface carries a relief map baked from the track's own ground, so ruts, bumps and
  tyre lines catch the light in game the way they do in the studio's 3D view.

### Fixed
- Braking bumps roll across the lane instead of standing up as spikes between the ruts.
- The start straight no longer has a single groove down its middle.
- Banner boards no longer stand off the track in another track's corner shape.
- Ruts no longer spike where they start in a corner.
- Trees no longer stand on the track.
- The finish arch stands on the ground instead of floating.
- Trees, signs and other scenery in the 3D track view stand the right way up.
- Sharing checks that every part of the upload was actually kept, and sends it again
  otherwise, so a share code always downloads in full.

## 2026-09-11

### Added
- Sort the server list by any column. Click a header again to reverse it.
- Star servers and switch the list to just your favorites.
- Star bikes, tracks and other mods in the Library to keep them at the top.
- Filter the server list by region, and hide servers with no riders (on by default).

### Changed
- The 3D viewer shows paints at full resolution, so logos and lettering on bikes and gear
  read sharply.
- Bikes with many paints open faster in the 3D viewer and use far less memory.
- Race mode is now a tab under Garage, next to Locker and Presets.
- The Library picks up tracks and other mods you add to the mods folder yourself, without
  pressing Refresh.

### Fixed
- A server's track panel recognizes tracks you have installed as a `.pkz`, even when the
  file is named differently from the track.

## 2026-09-10

### Added
- Protect in Frost's Studio shows who a file is already locked to. Add a protected file
  and its row names the GUID it is bound to.
- A Diagnose tab in Frost's Studio. Pick a bike to see which other bikes a model swap lines
  up with (a KTM swap fits the Husqvarna and GasGas too), or add protected files to see the
  GUID each one is locked to.
- Tracks built in Frost's Studio record which version of the track generator made them, in
  a `generator.ini` inside the track folder.

### Changed
- The Track Studio's ground picker reads Soil, Sand and Grass, and the 3D preview paints the
  riding line in the ground you pick.
- Picking a track's ground changes what it is made of, not its shape. Corners, berms and ruts
  stay as they are when you switch between soil, sand and grass.

### Fixed
- Objects in the 3D track view stand on the ground where the game puts them, on tracks you
  opened in an earlier version too.

## 2026-09-09 — v0.14.0 — A new name, and a Studio of its own

### Added
- FrostMod's status sits in the top bar, on every screen, with Start, Stop and Reload behind
  it. The dot says whether it is running and whether it actually reached the game.
- Interface size in Settings, from 90% to 160%. It scales the whole interface, not just the
  text, for a large or high-resolution monitor.
- Two download preferences in Settings. "Prefer dedicated-server files" takes the server
  build wherever a mod ships one, so a server machine can quick-install a whole selection
  without opening each mod. "Preferred download host" takes MediaFire, or whichever host you
  pick, ahead of the others when a mod is mirrored on several.
- Random track in the Track Studio. It draws a whole track from a number — no brief to write
  and nothing to wait for — and you edit it like any other.
- A Back button in the Designer. It returns to the start screen, which is where you pick what
  you are painting for, and it asks first if there is anything unsaved.
- Sort the server list by any column. Click a header again to reverse it.
- Star servers and switch the list to just your favorites.
- Filter the server list by region, and hide servers with no riders (on by default).
- Star bikes, tracks and other mods in the Library to keep them at the top.
- Sharing a track, files, a preset bundle or your logs — and installing one from a share
  code — shows a progress bar with about how long is left.
- A Game view switch in the 3D track view draws the ground exactly the way the game does,
  without the darkened hollows.
- Protect in Frost's Studio shows who a file is already locked to. Add a protected file
  and its row names the GUID it is bound to.
- A Diagnose tab in Frost's Studio. Pick a bike to see which other bikes a model swap lines
  up with (a KTM swap fits the Husqvarna and GasGas too), or add protected files to see the
  GUID each one is locked to.
- Tracks built in Frost's Studio record which version of the track generator made them, in
  a `generator.ini` inside the track folder.
- Generated tracks have goggle tear-offs dropped in the corners, the way riders leave them on
  a raced track.

### Changed
- Building a track on a Mac no longer asks you to put the game inside a Wine prefix. The
  Studio finds its own way to run PiBoSo's compilers, and gets one if the Mac hasn't got it.
- The app is now Frost's Mod Manager, with a new name and a new mark. Installing this
  version retires the old one for you: your settings, your disabled mods, your paint
  templates and your Launch at startup choice all carry over untouched. If you pinned the
  old app to your taskbar or Start menu, pin it again from the new one.
- The paint Designer, Paint Studio, Track Studio, the Rider and the content tools are now
  Frost's Studio, an app of their own. The Studio tab points you at it: it opens the app if
  you have it, and gets it for you if you don't. Your paints, tracks and presets are
  untouched — both apps read the same folders.
- Frost's Studio has a look of its own, and it is light. A dark surround pushes every colour
  you are judging lighter than it really is, which is the wrong way round for an app you pick
  paint in.
- The Designer uses the whole window. The sheet runs edge to edge, the setup row moved into
  the bar at the top, and the panels sit flat against the sides instead of boxing the work in.
- The tools are named down the left rather than drawn as icons.
- The Designer is called Designer editor in the tool list.
- The destination in the Designer's top bar is the picker itself, not a label of it. Starting
  from a paint or a PSD goes straight into the editor, so those never got asked where the
  paint was going — now you can say, and change it, without losing the work.
- Frost's Studio has its own mark: the snowflake, split into two paints.
- The Servers tab knows the tracks that come with MX Bikes. A server on Forest Raceway, Nevada
  or Holjes now says you have it, with the track's own picture, instead of pointing you at a
  download.
- It looks on mxb-mods for a track it doesn't recognise, ahead of the paid catalogues, and only
  offers something whose name actually matches the track the server named.
- Opening a server asks it for fresh numbers, so the riders, the session and the track are what
  they are now rather than what they were when the list loaded.
- A new base track. It is a walked lap now, and it measures like a published national: 1966 m,
  nineteen corners, and the corner shape and spacing read off Indiana and Southwick.
- Straw bales stand off the track edge rather than a fixed distance from the line, so tracks
  wider than 14 m get them.
- Race mode is now a tab under Garage, next to Locker and Presets.
- The Library picks up tracks and other mods you add to the mods folder yourself, without
  pressing Refresh.
- Shared tracks, paints, preset bundles and logs are hosted on filebin.net. A share code
  downloads for 6 days after it is made.
- The 3D viewer shows paints at full resolution, so logos and lettering on bikes and gear
  read sharply.
- Bikes with many paints open faster in the 3D viewer and use far less memory.
- Bikes in the 3D viewer catch a soft reflection, so exhausts and other metal parts look like
  metal instead of near-black, and the plastics show their true colour.
- The 3D viewer redraws a bike or track when its files change on disk, and new paints show up
  in the paint list without reopening it.
- The 3D track view draws the ground at its true height and in the game's own light and
  colours, so jumps look the size they ride.
- Scenery in the Studio's 3D view shows each object's own texture, on published and
  generated tracks alike.
- The Track Studio's ground picker reads Soil, Sand and Grass, and the 3D preview paints the
  riding line in the ground you pick.
- Picking a track's ground changes what it is made of, not its shape. Corners, berms and ruts
  stay as they are when you switch between soil, sand and grass.
- Generated tracks use real objects only: trees from published tracks, and Indiana's own
  start/finish arch, edge stakes and barrier in place of the drawn ones.
- Generated tracks have a backdrop: a wooded bank rising beyond the edge of the site, a
  thicker wood behind the track, fewer lone trees beside it, and more poles and banners at
  the distance published tracks place them.
- Scenery lifted from a published track keeps each part's own texture: trucks, vans, trees
  and the watch tower show their real colours, tree leaves are see-through around the edges,
  and banner boards with scrambled textures are left out. Pines are green from the trunk up.
- New track layouts always leave room beside the opening straight for the start, so the
  starting gate never stands on another part of the lap.
- The start straight is shorter and funnels into a tight first turn you have to brake for,
  with ruts, braking bumps and worn dirt the whole way like the rest of the track.
- The finish line and its arch stand at the top of the finish jump's take-off, high enough to
  jump under, and the arch reads FINISH in white on black and gold.
- Jumps come in more kinds: singles, doubles, triples, a table with a single after it, wave
  sections and step-downs, and the lap climbs and drops along its straights.
- Jumps on generated tracks are about 70% of their old height, with longer, gentler faces and
  clear ground in front of them to build speed. The finish jump keeps its full height, with a
  long deck and a long, gentle face.
- Jump faces curve up from the ground and run straight to the lip, meeting the deck flush.
- Jump faces carry wide, spread-out tyre scuffs instead of thin grooves down the middle.
- Corners carry more ruts, across to the outside of the turn, not only on the inside line.
- Tight corners carry a comb of ruts, one for each line riders take, with a ridge between
  each. They vary in width, some start part way through the turn, and one can run into the
  rut outside it or split in two, the way a ridden corner does.
- Generated corners are cut deeper and carry the chop a wheel feels, so a turn has a rut
  wall to lean on.
- Generated tracks are cambered across their width, so a corner leans the way a built one does.
- Braking bumps come one or two at a time on the way into corners: long rolling waves, big
  enough to feel, never inside a rut, with darker packed soil on their back faces.
- Generated tracks paint a darker dirt on the track only, with dark tyre lines and rut
  floors showing through it, so the ruts are easy to see. The rest of the site is dark soil,
  dry patches and grass.
- The dirt and grass on generated tracks use the relief maps of a published track and are
  sharper up close.
- The riding surface carries a relief map baked from the track's own ground, so ruts, bumps and
  tyre lines catch the light in game the way they do in the studio's 3D view.
- Generated tracks are lit like published ones: a lower sun and softer light, so ruts, bumps
  and jump faces show their shape in game.
- Generated tracks no longer have large patches of dark shadow.

### Fixed
- The 3D bike view no longer draws faint diagonal banding across the bodywork.
- Trackside scenery in the 3D viewer no longer stands in slabs of flat grey. A track whose
  textures the viewer can't read now leaves its banners and foliage out rather than drawing
  them blank.
- Trees keep their colour when you pull the camera back, instead of going black across the
  paddock.
- The black shapes standing over some tracks are gone. They were shadows, drawn as if they
  were solid.
- More tracks show their real ground in the 3D viewer. A track's normal maps are stored a
  little differently from its colour sheets, and reading them the same way stopped the viewer
  part way through a track's ground.
- The Settings descriptions for the profiles folder and the game install folder name the
  game you are set up for.
- New paint in the Designer's menu threw away whatever was on the canvas without asking.
- The buttons in the unsaved-work dialogs were three different sizes.
- Objects in the 3D track view stand on the ground where the game puts them, on tracks you
  opened in an earlier version too.
- Trees, signs and other scenery in the 3D track view stand the right way up.
- A server's track panel recognizes tracks you have installed as a `.pkz`, even when the
  file is named differently from the track.
- Sharing checks that every part of the upload was actually kept, and sends it again
  otherwise, so a share code always downloads in full.

## 2026-09-08 — v0.13.7 — Servers, live share codes and a new 3D view

### Added
- A Servers tab that lists every MX Bikes server, with the real ping to each one, the track
  actually being ridden and the operator's own location label.
- The list keeps working while MX Bikes is running. It asks each server directly rather than
  the master list, so nothing competes with the game for your account.
- Servers advertising cheats are hidden, by the same rules FrostMod uses in the game. The tab
  says how many it hid and lets you look at them.
- Clicking a server opens it: who is on it, the session in progress and how long it runs, the
  weather and conditions, which bike categories and models are allowed, the licence class it
  requires, whether it forces cockpit view, bans aids or limits tyre sets, and its addresses.
  Opening one asks it for fresh numbers rather than showing what the list last saw.
- A server's details name the track it is running and show its picture when you already have
  it, and point you at the shop or MXB Hub when you don't.
- The list marks the rows with riders on paint sync, so you can see where your paints will
  actually show up without opening each server.
- Share codes that keep updating. Turn on "Keep it updated" when you share and you get a short
  code to send once. Publish a new version and everyone who pasted it gets it — no new link,
  no new code.
- A Live share codes list under Import: what you publish, what you follow, and which ones have
  a new version waiting. Turn on Auto and they install themselves.
- A Ranked tab beside the servers: your MXB Ranked rank, MXP and season stats for Global, MX
  and SX, plus your last 50 races with the track, your position and the points. Nothing to
  sign in to — the app works out your MX Bikes GUID from Steam, and the same box looks up
  anyone else.
- Build a track and ride it without leaving the app. Press Build & install and the app fetches
  PiBoSo's track tools, compiles the track and puts it in your mods folder, ready to pick in
  MX Bikes.
- A track can be laid out from a seed, without waiting on a model: a closed lap that never
  crosses itself, with the corner count, turning and jump density published tracks carry.
- A progress bar while a track compiles, saying what it is working on and how far along it is.
  It shows in the top bar from anywhere in the app and keeps building if you leave the Track
  Studio.
- Seven colorways in Settings — Frost is still the default; Ember, Moss, Violet, Rose and
  Slate move the whole window, not just the buttons. Plus Retro, which goes further: amber
  phosphor, monospaced type, square corners and a scanline over the window.

### Changed
- A new look. Navigation moved out of the sidebar into a bar across the top, so mod artwork
  gets the full width of the window — seven mods to a row instead of five. Locker and Presets
  sit together under Garage, Race mode has its own place, and every page puts its filters,
  categories and search in one bar under the navigation.
- Text is set in Barlow, which ships inside the app so it reads the same offline.
- Browse opens on a full-width banner for the newest mod, so you can see what you are
  installing before you click it.
- The 3D viewer draws a track's ground the way the game draws it: each layer's own sheet,
  tiled the way the track states, through the track's own masks. Published tracks used to come
  out one flat brown, because the colour was taken from the surface data a track uses for grip
  rather than from what it is painted with. Indiana now shows its dirt, its ruts and the
  gravel round the paddock.
- Trackside scenery wears its own textures. Every object takes the sheet the track itself says
  it wears, rather than one worked out from the order they are stored in — so banners show
  their sponsors, the inflatable gates are back to full colour, and the treeline is leaves
  instead of bark.
- A track's sky in the viewer shows the dome it ships, at sixteen times the detail it was
  drawn at, and settles on the track's clear weather instead of picking a different one each
  time you open it.
- Coming back to the Library is instant. It no longer re-measures every mod folder each time
  you leave the page and return, or switch between its tabs.
- A share code goes on your clipboard the moment the upload finishes, even if you left the app
  to wait, and it says which of its files you already have before you import it.
- Sharing is quicker. The app packs straight out of your mods folder, sends and fetches three
  parts at a time, fills one progress bar for the whole thing, and unpacks beside your mods
  folder so files are moved into place rather than copied across drives.
- The track creator is laid out the way you work: the lap as a numbered list on the left, a
  plan view of the circuit in the middle, and the numbers for whichever step you pick on the
  right. You can add straights and turns to a lap, not just jumps.
- A track you build reads like somewhere that has been ridden. The soil, the riding line, the
  packed floor of a rut and the grass are photographs of ground; jumps are sized to the speed
  the lap actually delivers and stand on pads cut level under them; ruts are rounded with a
  bank of material beside each one to lean on; corners wear three or four lines rather than
  one; and every jump face carries tyre marks fanned towards the side the last corner sends
  you in from.
- The start is its own straight beside the circuit, the way a real one is: forty gates on a
  54 m pad, a sprint, and a turn that joins the lap at turn one. A flying lap never crosses
  the gates, and the ground behind the row is scenery rather than track.
- A track you build has things standing beside it — white marker blocks along the outside of
  a corner, stakes down each edge of the riding line, printed sponsor boards bolted into runs
  down both sides, hay bales, a gantry over the start, and a wood of mixed pine and broadleaf
  behind. A tree, a bale, a board and the gantry stop a bike; a stake does not, so clipping
  one costs you nothing.
- Generated tracks stand under a photographed sky — a full 360 degree panorama with cloud
  banks and a sun in it, in place of the drawn one.
- Rain changes the ground. Every soil layer ships a wet sheet with its own reflection, so a
  rainy race runs on dark, shining dirt.
- A mod's screenshots are shown whole on its page. Clicking one opens it full screen, where
  the arrow keys move through the set and Escape closes it.

### Fixed
- Sharing a large preset or track works again. The host stores files by their contents, so
  once it had kept only part of an upload it handed back that same broken copy every time the
  same file was shared — no amount of retrying could shift it. A share that comes back short
  is now cut into different pieces and sent again.
- Every slice of a share is checked against the size it should be, on the way up and on the
  way down, so a code no longer downloads without complaint and then refuses to open.
- The Library shows a mod's real name and picture after it has been replaced by a new version
  of itself, instead of keeping the first one it ever saw.
- Buttons that pair an icon with a label — Refresh across the app, and the rest of the plain
  buttons — put a space back between the two instead of running them together.
- Tracks show their whole ground in the 3D viewer rather than the first layers of it, with the
  masks landing where the track is: Indiana draws all six of its layers, and tracks built in
  the app draw all seven of theirs.
- Trees keep their colour when you pull the camera back, and the black shapes standing over
  some tracks are gone — they were shadows, drawn as if they were solid.
- Tracks that name their textures plainly, without PiBoSo's suffixes, are drawn painted rather
  than grey, and trees are drawn on the tracks whose foliage sheets the viewer used to skip.
- Tracks you build match their own map. The ground was being handed to the compiler upside
  down, so the jumps and ruts sat mirrored against the paint, the mini-map and the racing line.
- The picture a track is listed by shows the colours it will actually have, rather than
  turning a green field into a desert.
- Generated tracks state their lap length, so the game and the app's track info show it
  instead of leaving the line blank.
- Generated laps no longer run over their own ground, and a long circuit no longer runs out of
  room part-way through being written.
- Riders start on the gate row. Every position in a track's race data is stated against the
  lap, and the gates were being written against the start straight, which put the field across
  the middle of the track.
- The pit lane counts as pit lane, so sitting in it isn't scored as leaving the track.
- Servers whose address the master reports in IPv6 form can be joined, and a server the game
  genuinely can't be pointed at says so instead of offering a Join that goes nowhere.
- The page you get when something goes wrong offers one way out — Reload app.

## 2026-09-04 — v0.13.6 — Paint sync, in beta

### Added
- Paint sync is in beta. The app knows which server you are on, so the paints you see are
  the ones the riders around you are actually wearing. Ride a few sessions with it on and
  tell us how it went — what worked, what didn't, and what you want it to do next.
- Presets has a Feel tab. Save your throttle, lean, rider aids, camera and graphics quality
  under a name, and switch between them with one click — a soft Supercross setup and a
  snappy outdoor one, without walking the Options screens again.
- Feel presets share like look presets do. The code carries the settings only, so it never
  touches the receiver's bindings, controller or screen mode.
- Open a saved feel to see every setting inside it, grouped and named, and change any of
  them without going back into the game.
- Duplicate any preset, look or feel, so you can fork one you already race and change a
  single thing.

## 2026-09-02 — v0.13.5

### Added
- Your rider name now comes from the game itself, so the name other riders see is the name
  your paints are matched on. Nothing to type, and nothing to set up.

### Fixed
- The track creator's left column scrolls, so the install and export buttons stay reachable
  on a short window.

## 2026-09-01 — v0.13.4 — Ground under the track

### Added
- Generated tracks carry their ground. An installed track has graphics instead of a black
  surface, and no longer needs TerrainEd to be rideable.
- Settings shows how many paints other riders' syncs have put in your mods folder, with a
  button that takes them back out. Paints you have edited since are kept.
- The diagnostics dashboard searches: riders by name, GUID, Steam id or account id; files by
  name, hash, signer, or anything the file claims about itself.
- Every rider has a page — their identity, last report, the servers they have been seen on,
  and every file their game has loaded.
- Every file has a page listing everyone who has loaded it, per build.
- Diagnostics lists are paged, with a page count and numbered links.

### Changed
- Locked content is something you switch on in Settings, and applies only to games started
  with Play.
- Mods folders on a sync tool are read once per game session rather than every two seconds.
- The diagnostics dashboard is four views behind a nav instead of one long page, and the
  tables carry the information the prose used to explain.
- Rule notes show on the rules page, and a Flag or Clear button returns to the page it was
  pressed on with its filters intact.
- The map-loader tracer reads a whole track graphics file, and stops where it can no longer
  be sure instead of guessing past it.

### Fixed
- The game opens again after being closed once, without having to quit MXB App from the tray
  first.
- A generated track's ground lights and renders: every layer ships a normal map, writes its
  blend mask the way the game reads it, carries a material record, and names each texture the
  way the game caches it.
- The starting gates sit across the track rather than off to one side, and there are forty of
  them at the spacing every published track uses.
- A FrostMod plugin installed into the game's own folder is kept up to date with the FrostMod
  the app manages, instead of staying on whatever version it was installed at. One that can't
  be updated is renamed so the game stops loading it, and can be renamed back.
- A warning when your mods folder is inside OneDrive or another sync tool, which is what makes
  the game sit on a black screen while it loads.
- Auto-reload waits for the game to finish loading when the mods folder is on a sync tool, so
  a folder change during startup no longer leaves the game on a black screen.
- A custom rider model no longer turns up upside down and facing backwards in the 3D preview.
  The viewer now checks the result — skin at the top, name and number on the back — and turns
  the body again if the first guess was wrong.

## 2026-09-01 — v0.13.3 — Nothing you didn't ask for

### Added
- A tool that traces exactly which bytes MX Bikes reads out of a track's graphics file, by
  emulating the game's own loader. Groundwork for generating tracks the game can ride without
  running TerrainEd.
- Track generation reads a published track's own centreline out of its height file, so a real
  lap's corners, their radii and its straights can be measured directly rather than guessed at.
- A generated track carries its centreline too, and is measured by the same code as a
  published one.

### Changed
- MXB App stays off at login unless you ask for it. Launch at startup is off by default, and
  the toggle is in Settings for anyone who wants the app waiting for them.
- Paint sync only asks about the server you are actually on. Starting the game no longer
  fetches every rider's paints from every server on the registry — the paints for your grid
  arrive when you join it. The Sync button still checks everywhere if you ask it to.
- Instant refresh looks before it leaps. Applying a look to a running game re-runs one of the
  game's own routines, at an address that is only right for the build it was read from. The
  app now asks the game what is actually mapped there and does nothing if it isn't the game's
  own executable code — and writes the running game's build to the log either way, so a game
  update that moves the address can be noticed rather than crashed into.
- Diagnostics say more about each file loaded in your game: its size, when it was built,
  whether Windows trusts its signature and who signed it, and the company and product it
  claims to be. A file can be read the first time it is seen instead of only recognised.
- Generated laps are laid out the way published tracks are built: corners made of several arcs
  that tighten into the apex and release out of it, far more corners than straights, and a lap
  that wanders instead of running round a rounded rectangle.
- Jumps come in a mix — a handful of big ones and a lot of small ground — instead of one size
  repeated down the lap.
- Ruts, berms and banking are built to numbers measured off ten published tracks.
- Straights carry worn ground rather than being smooth between the corners.
- The starting track is built on a hillside. It climbs 22 m round the lap, which is what
  Indiana does — half of the published tracks climb more than 20 m, and a flat plot rides
  like a car park.
- The racing line is chopped up at the scale of a wheel rather than a jump, and the field
  around it is smooth. It used to be nearly as rough out in the grass as it was on the line.
- A track's edge is crisp against the field rather than fading out over a wide shelf.
- The lap is routed to its ground rather than dropped on it — turned and shifted to the
  placement that lies along the hills instead of across them.
- The track runs over the hills instead of past them — it climbs and drops the way a hillside
  track does, rather than sitting flat with scenery in the distance.
- A venue has banks and spoil hills around it, the way a real one does — the thing that makes
  a plot look built rather than generated.
- A track can be built on a hillside. The ground falls across the plot the way a real one
  does, instead of being a bumpy plain — which is most of why the land around a generated
  track never looked like the land around a real one.
- The starting track's corners are as tight as a published track's: a median 12.6 m through
  their tightest point, where Indiana's is 10.6 and ours used to be 18.2.
- Jumps are built rather than dropped on. A takeoff ramps up over ten metres instead of five,
  the ground either side dips where the dirt for it came from, and no face is steeper than
  dirt will stand — a big double's lip was a 65° wall and is now a 30° face.

### Fixed
- Cloud sync tidying up behind you no longer asks the game to reload its mods. OneDrive,
  Dropbox and iCloud all take back the contents of files they think you have stopped using,
  and to the folder watcher that looked exactly like a mod being installed — so the game was
  sent to re-read a track that had left the machine, at a moment nobody chose. Those changes
  are now ignored, and the log says which files and how to keep them on the device.
- Switching MXB App off in Windows' list of startup apps sticks, and Launch at startup in
  Settings follows it.
- Installing a generated track no longer crashes the game. It ships without graphics rather
  than with graphics the game cannot read, and the Studio says so.
- More of the crash at track graphics: the ground sheets in a track's graphics file were
  written in a shape the game cannot read past.
- The map-loader tracer stops at the end of the file instead of reading zeros past it.
- Two of the four values every vertex of a track's graphics file carries were left at zero.
- The terrain in a track's graphics file is cut into tiles, so no single piece of it is too
  large for the game to build a buffer for.
- A corner banks the outside of the turn.
- Ruts read as ridden ground rather than as a set of parallel lines running the whole lap.
- The ground either side of the track no longer carries fine streaks fanning off every corner.
- The starting track is a lap that folds through its own middle instead of a regular star.
- A step-up no longer leaves a cliff across the track at the start line. A lap that steps up
  somewhere now falls the same amount over the rest of it.

## 2026-09-01 — v0.13.2 — Tracks that load

### Added
- Share from wherever you're already looking. Manage shares any mod in its list, switched on
  or off — a mod it has parked is still a file, and the code says where it goes rather than
  where it currently sits. The Locker shares a model or sound set: right-click the one you
  want, including the one you're riding.
- Paste a share code anywhere in the window. Ctrl+V over any screen opens the import with the
  code filled in. A paste into a box you're typing in is left alone.
- Designer: a normal or roughness sheet opens on the parts its base sheet covers, and starts
  from the model's own map — the vents and the seat weave already in it — rather than a blank
  canvas. A normal map with none to copy starts flat rather than black.

### Changed
- Bikes wear their normal maps in the 3D preview, so a shroud has its curve and a seat its
  grip instead of drawing as a flat colour. A paint can supply its own.
- Protecting content is faster. A mod is locked for several buyers at once instead of one
  after another, and each file is sealed in a single pass, so four buyers now cost barely
  more than one and a folder of paints finishes in a fraction of the time.
- Track diagnostics keep protected tracks protected: for a sealed track the report gives
  the layout probe's findings without listing the files inside it or their contents.
- Paint Studio and the Designer open on the KTM 250 SX-F when it is installed, rather than on
  whichever bike sorts first alphabetically.
- Which model writes the track is a setting (`TRACK_MODEL`) rather than a code change.

### Fixed
- Installed tracks load and ride. The track's graphics file carries its ground and its
  material records in the shape the game reads, the sound config says something, and the lap
  length sits in the field published tracks use it for.
- The track's picture in the game menu faces the same way as the route drawn over it.
- A generated lap comes back as a clean loop that never runs over its own ground. Five of six
  briefs now come back clean where none did before.
- Designer: a sheet whose parts are tiled — the number plates, a tiled exhaust — shows those
  parts where the game reads them, instead of off the edge of the sheet.
- Designer: the sheet list no longer offers a name that another paint misspelt — the KTM
  250 SX-F's normal map is `plastics_n`, and a paint beside it calls its own `plastics-n`,
  which the bike asks for on no part of itself.
- The 3D preview shows the livery on a bike's side and front number plates, instead of the
  blank plate the model carries there.
- Settings carried over from an older build are written down the first time they are read,
  so the app settles them once at startup instead of re-deciding them on every check.

## 2026-08-31 — v0.13.1 — Tracks that look ridden

### Added
- A FrostMod flags box in Settings. What you type there is handed to FrostMod the next time
  it starts, after the flags the app already sends.
- Installed tracks carry the ground they are painted with, and a gfx.cfg so roost is the
  colour of the dirt.

### Changed
- Track Studio installs a track into your MX Bikes mods folder, where the game reads its
  tracks from. If no folder is set yet, it says so instead of installing.
- A track installed from Track Studio is packed the way the game reads tracks, so it turns up
  in the in-game list.
- The track file names the artwork it ships and states its lap length in metres.
- Generated tracks come with real ground textures — soil with clods, grit and straw in it, at
  the size and resolution published tracks use.
- Corners wear a bundle of ruts across the track and carry them out onto the straight, the way
  a ridden corner does.
- Braking bumps on the way into a corner and chop on the way out.
- The edge of the riding line wanders, with a ridge of spoil along it.
- Four painted bands instead of three — field, graded shoulder, riding line, grass — and every
  boundary between them is torn rather than drawn.
- The ground away from the track has metre-scale relief in it.
- Ground sheets tile at a fixed size on the ground, so a long track and a short one get soil of
  the same grain.
- Generated laps have more corners, and more variety in them.
- Track generation works. It had never actually run against the model — the schema compiled
  to a grammar the API rejects, on every model — and the lap, the plot and the height budget
  are now worked out rather than asked for.
- Generating a track costs about a fifth of what it was going to.
- The 3D preview has a full-screen button.

## 2026-08-31 — v0.13.0 — Secure tracks

### Added
- Secure tab: pick one or more tracks and type a buyer's Steam ID, and the app writes an
  encrypted copy plus a key locked to that account beside each track. Your original is left
  untouched — you send the buyer the two generated files.

### Changed
- A protected track now appears in the in-game track browser from its secure files alone: the
  injected client feeds it into the folder scan and decrypts it on load, on the machine signed
  into the account it was made for. No original and no plaintext left on disk.
- The app builds what it loads from the secure files present in your tracks folder, so a buyer
  only has to drop the two files in.

## 2026-08-31 — v0.12.6

### Changed
- Paint sync makes one request where it used to make two: saying where you are rides along
  with asking who else is here.
- The sync heartbeat runs every 3 minutes. A rider joining still pulls within seconds — the
  heartbeat covers someone already there changing their look.
- Sync only says you are on a server when you are on one.
- Usage counts are sent every half hour, and stop for the run if the server has had enough.

## 2026-08-31 — v0.12.5

### Changed
- Paint sync is off by default. Turn it on in Settings → General.
- A sync only reaches into the running game when it has actually installed something.

## 2026-08-31 — v0.12.4 — Paint sync, on every server

### Added
- Paint sync works on any server, not just ours. The app reads the server name out of the
  running game, so a public server syncs the same as a private one and the host installs
  nothing.
- No invite code. The app signs itself up the first time sync runs, the same way voice does.
- Paint sync is on by default, with a switch in Settings → General to turn it off.
- Starting the game from Steam or a shortcut now syncs too. Only the Play button did before.
- A rider joining after you triggers a sync straight away. The app watches the entry list
  and pulls within a few seconds of a new name appearing, instead of waiting out the
  45-second heartbeat.
- A feature's ground height is set on its own row in the track editor, and features can be
  dragged along the height strip.
- A Height/Shape pill on that strip. Height shapes the ground the track runs on; Shape
  shapes the thing built on it. A straight only gets Height — it has ground, not a shape.
- In Shape mode a jump's outline is the jump: drag the top of a tabletop to set its height,
  its far end to set its length, the far side of a double's gap to set the gap, a whoop's
  first crest for spacing and height, its far corner for how many crests. Corners with
  nothing behind them sit there as anchors rather than pretending to be adjustable.
- Handles ride the height curve, so a jump on a hill is grabbed on the hill rather than at
  zero.
- Jumps can be drawn point by point: click to add a point, drag to move it, double-click to
  take it away. A jump drawn this way keeps its points; nothing turns a tabletop into one
  behind your back.
- Anonymous usage counts, so which pages and features actually get used is knowable. The
  app sends a random install id, its version, the OS, the title, a session count and
  counters for named pages and features — never your name, your files or your address.
- A switch in Settings → General turns those off, and the welcome slideshow says it is
  there.

### Changed
- The sync line in the sidebar is no longer behind the experimental toggle.
- The Manage tab is called Race mode, which is what its own help text has always called it.
- Join server only appears when there are servers to list. Until the app can read the
  game's own browser, an empty list behind a button is worse than no button.
- Paint sync has its own Settings page — what it published, what it pulled, your GUID, and
  any paint it declined to overwrite. It used to live on the Servers tab.

### Removed
- The Servers tab, and the experimental toggle that revealed it. Creating and hosting
  servers is out of the app for now. Joining one by address is unaffected and no longer
  hidden.

## 2026-08-31 — v0.12.3

### Added
- The lap list groups by segment: each corner and straight heads a section holding the
  jumps on it, collapsible, with a count when it's shut.
- Adding a feature scrolls to it and flashes the row. It lands in the emptiest stretch of
  lap, which is rarely where you were looking.
- Name, author and location are proper fields rather than headings, and all three end up
  in the track's `.ini`.
- Install writes the `.trh`, a `.map`, the `.ini`, the `.amb` and both UI images. It used
  to write two files. Still missing is the `.rdf` — start gate, pits and cameras — which
  only TrackEd writes.
- Each feature row carries its kind's colour, and hovering a row lights that feature up in
  the 3D view.

### Fixed
- A berm stranded on a straight by a segment edit is moved onto the nearest corner and
  fitted to it. It used to be dropped without saying so.
- Applying a model swap no longer says the bike changes in the running game. FrostMod
  dropped the live re-apply in v0.9.11 because it crashed the game, so the app now tells
  you what actually has to happen: switch bike category away and back in the garage.
  Reselecting the same bike doesn't load the new model.
- FrostMod's own in-game note said to re-select the bike, which doesn't work either. It
  says the same thing as the app now, in FrostMod 0.15.4 — which the app installs for you.

## 2026-08-31 — v0.12.2

### Added
- Settings → FrostMod lists the nine replay camera slots. Open one to see where its keys
  fall, drag a key to move it, change what a key does, and set how the path flies.
- Camera paths can be exported and imported, so one can be passed to someone else.
- Respace by distance, for a constant-speed dolly. A cut keeps the length it was given.
- The panel says when the replay camera can't run on your game build, and why. That reason
  only existed in a log file next to a DLL before.
- FrostMod's eleven new replay camera actions are in the key list.
- The camera itself learned to aim at a rider, cut between shots and fly with a handheld or
  drone rig, in FrostMod 0.15.3 — which the app installs and updates for you.
- The track editor shows the 3D preview beside the lap instead of over it, and paints every
  feature kind its own colour so a row in the list and a lump on the ground match up.
- Features can be added and removed in the editor, and a track's name and author edited.

## 2026-08-31 — v0.12.1

### Added
- Settings → FrostMod now lets you rebind the replay camera editor's keys. The game reads
  the same key at the same moment, so `S` for save also moved the camera for anyone with
  `S` bound to move-backwards; now you can put the action on a key the game doesn't use.
- The hide-overlay key (`F7` by default), which hides everything FrostMod draws for
  recording a replay, is rebindable there too.
- Keys are written into FrostMod's own config, including a plugin-folder install, and take
  effect the next time the editor opens.

## 2026-08-30 — v0.12.0 — MXB Hub, and PSD support in the Designer

### Added

- MXB Hub tab. Browse the shop.mxb-hub.com catalogue and install anything your account owns,
  free mods included. Mods hosted on MediaFire and similar install from here too.
- Protect tab in Studio. Lock your files to specific riders by GUID, one folder per rider.
- The app reads your GUID from the running game, so you no longer have to wait for a server
  to see you connect.
- The Designer opens and exports Photoshop files with layers intact.
- "Stock as base" paints a bike's stock texture into your sheet, so you can add a number and
  save it as-is.
- Mod pages show who made it, with a link to their page on the catalogue.

### Changed

- Picking a model fills in the sheets it needs, instead of opening empty.

### Fixed

- Mirror works on one-piece bodywork like seats and tanks. It used to fail on most of a bike.
- A decal mirrored onto a narrow panel comes out the right size.

## Unannounced — voice chat

Kept out of the release notes on purpose: voice is off by default and has not yet been
tried on a live server with a real grid on it. Both entries fold into the notes of
whichever release turns it on.

### Added

- **Voice chat, on any server, with nothing to set up.** Turn it on, pick a microphone, and
  that is the whole of it: joining a server puts you in voice with everyone else there who
  has the app. There is no second program to install, no account to create, no code to share
  and nothing for the server owner to run — it works the same on a server we host and on one
  that appeared this morning. Your voice goes straight to the other riders rather than
  through us, so it costs nothing to provide and nobody is relaying what you say. Push to
  talk by default, with the mic key you already set. Settings shows who is in the room, who
  is talking, and a mute button for anyone you would rather not hear.

### Changed

- **Voice now works whichever way you joined a server.** It used to start only when the app
  itself launched the game at a server, which left out everyone who picks one from the game's
  own browser — and quietly kept you in the old room if you moved servers without quitting.
  FrostMod knows which server the game is on and now says so, so voice follows you. It also
  knows your race number, which is what will place your voice on the track when proximity
  lands. Riders are grouped by the server's own name, because that is the one thing everyone
  on it sees the same — an address only reaches the people whose app launched the game, and
  half a grid in one room and half in another is the failure that looks like nothing is
  wrong.

## 2026-08-29 — v0.11.3 — A track viewer that draws the whole track

### Added

- **The track viewer draws what stands on the track, not just the shape of it.** Until now a
  track opened as bare ground: the right ruts, berms and jump faces, but nothing standing on
  them, so a supercross floor and a national circuit read much the same. The viewer now draws
  the track's scenery too — the tents and awnings, the hay bales and tyre walls, the banner
  lines and fencing, the trailers in the paddock, and the landscape beyond the track's own
  square — all in the places the track itself puts them. **Objects** in the header turns it
  off again.

  It also marks what a track places but ships no model for: every marshal post, every TV
  camera and every crowd sound source, each as a pin standing on the ground where the track
  states it. That the pins land on the ground rather than near it is the check that the
  scenery is in the right place at all — a track states its marshals' heights, its terrain
  states the ground's, and nothing makes the two agree except reading both correctly.

  It is drawn in the track's own colours, not a flat grey: the `.map`'s surfaces come out
  with it, so the tents are the tents and the dirt is the dirt. Foliage, crowd and fencing
  are cut-outs rather than the solid slabs they would otherwise be — a track's own naming
  says which surfaces carry a cut-out, and drawing those without one turns a treeline into a
  wall and buries the track behind it.

  It arrives in stages rather than all at once. The terrain draws first, then the scenery's
  shape, then the colours on top of it — because pulling a track's map out of its archive is
  nearly all of what a look at one costs, and the shape of the place is worth having on
  screen while the hundreds of megabytes behind its colours are still being read. The header
  says which stage is still running. Both halves are cached, so opening the same track again
  skips the archive entirely.

  Click anything standing on the track and it lights up on its own. The scenery arrives as one
  mesh, but the things in it are separable — an exporter welds a tent to itself and to nothing
  else — so the viewer recovers the pieces a track was built from and names the one you point
  at: how many triangles it is and how big it is in metres. A published track comes apart into
  ten thousand of them, the largest five metres across.

  The ground keeps its own colour while it does. The grain is measured against the sheet's own
  average brightness, so it varies the surface without dragging it darker — tiling a dirt or
  grass sheet raw turned a dry circuit muddy — and only the sheet's luminance is used, never
  its hue. A track with no dirt sheet of its own is left alone rather than tinted with
  whatever else it had.

  The ground keeps its detail when you get close to it. A track states its surface at about a
  third of a metre per sample, height grid and surface picture alike, so anything nearer than
  that was interpolation — a soft brown smear. The track's own ground sheet is now tiled over
  the terrain and multiplied into it, which puts the grain back at whatever distance you care
  to look from. It says what the ground is made of, not what is where.

  And where a track ships one, that grain has relief rather than being a picture of relief.
  Half the tracks measured carry a normal map beside their ground sheet — the sheet that says
  which way the surface faces rather than what colour it is — and it is now tiled with the
  colour it belongs to and lit by the track's own sun, so a rut catches the light on the side
  facing it. Gently: one sheet is standing in for every surface a track has.

  Which sheet gets picked is read as words rather than letters. A track's ground was chosen by
  looking for `dirt` or `sand` anywhere in a name, which on one track picked `logo-dirtmaster`
  — a logo — and on another a sponsor's banner, and a near-flat sheet tiled over a track does
  nothing at all. Names now split into their words however they were written, capitals
  included, a word only counts whole, and a name carrying `logo`, `banner`, `sign`, `marker`
  or the like is not ground however grounded the rest of it sounds. A track may also name its
  riding surface after itself — SandPoint calls it `track-dark` — which is now read as ground
  where nothing better is offered. All sixteen installed tracks find their ground, against
  thirteen before, three of which were finding the wrong thing; nine find its relief, against
  three.

  A track that places props of its own draws its scenery again. The props a `.scr` puts down
  are added to the same mesh as the rest, but they were not being numbered as pieces — and the
  viewer works out where the surfaces begin from the piece count, so a mesh short of ids reads
  past its own end and is thrown away whole. Abydos was sixteen thousand prop triangles short
  and drew nothing at all. Each placed prop is now a piece like any other, which is also what
  makes it something you can point at.

  A track that states no surfaces of its own draws its terrain again. Tiling the ground sheet
  over it read the coordinates three.js sets up for a surface picture — which a track without
  one never has, so the shader failed to build and the terrain drew nothing while its scenery,
  sky and markers all drew fine. The grain now carries its own coordinates and works with or
  without a picture under it.

  A track that states no surfaces at all is drawn in the colour of its ground rather than by
  height. Two of the installed tracks ship no coverage data, so the viewer fell back to an
  elevation ramp — green in the hollows through to white on the high ground, which on a sand
  circuit is not a legend anybody asked for. Where the track's own ground sheet is known, its
  average colour is used instead and the shape reads by its shading alone.

  The ground sheet is cached with the rest. Finding it means inflating candidate sheets to
  check a normal map really is one, and that was happening on every open.

  A track is lit and hazed the way it says it should be. Its ambience file states a sun
  colour, an ambient, and a fog — the viewer used one fixed rig for every track and ignored
  all of it. The haze is thinned to something a whole track can still be seen through: a
  track's own figure is written for a rider looking down a straight, not for a view of the
  entire place at once, so the colour and the relative thickness are the track's while the
  depth it acts over is the view's.

  A track now sits under its own sky. Every one ships a dome and a backdrop and names them in
  its ambience file, and the viewer was throwing both away — a track ended at a hard edge with
  black beyond it. They draw with the track's own picture on them, lit from where the track
  says its sun is.

  What stands on the track is lit from above rather than from below. Every piece of scenery
  was being drawn back to front — the game's meshes are wound the other way round, and the
  view already mirrors them, so reversing them again put every face the wrong way out. Drawn
  double-sided that shows up not as holes but as light: the sun landed on the underside of
  everything. Small props got away with it; a track that surrounds itself with landscape did
  not, and Abydos's dunes drew as a black apron around the circuit. They are dunes now.

  Where a track's surfaces can't be read, its cut-outs are left out rather than drawn wrong. A
  quarter of a map is foliage, crowd and netting — flat cards that are a tree only once an
  alpha channel has cut the tree out of them, and drawn plain they are thousands of standing
  sheets of paper hiding the track behind them. Tracks whose surfaces do read keep every one
  of them.

  Ground colours are drier. A surface id names what the physics does, not what a track looks
  like, and a lawn green on a dry circuit was the loudest wrong thing on the screen — the same
  hues now sit closer to earth, so a surface a track named loosely reads as ground.

  Props can be written back out. A track's `.scr` is the one part of it that states where a
  thing goes in plain text, and the game reads it at load — so it is where anything placed in
  the app ends up. What goes out reads back as what went in, and an existing file is left alone
  unless replacing it is asked for.

  A track carrying no scenery is left alone rather than reported as a failure; some ship none
  at all.

### Changed

- **The log now records which GPU the 3D views are drawing on.** Both viewers draw through
  the graphics card, but a Windows machine with a driver Windows doesn't trust drops them to
  a software renderer instead — same picture, a fraction of the speed — and nothing said so.
  Opening a 3D view now writes the adapter it got into the app log, flagged as a warning when
  it turns out to be software, so "the viewer is slow" can be answered from the log a player
  already sends.

## 2026-08-29 — v0.11.2 — Install a pack one bike at a time, and a preview that fills the window

### Added

- **A bike pack installs as the bikes inside it.** The OEM bike pack is 54 machines and a
  tyre set in one 3.8 GB archive, and until now it arrived as a single row reading "Mods
  folder" — all of it or none of it, with no way to see what was in there. It is now listed
  the way it is built: every bike by its real name and class (*KTM 450 SX-F 2023 · MX1 OEM*),
  its size, and a checkbox. Take the four you race and leave the other fifty. **Select all**
  and **Select none** sit in the header, because a fifty-five-row list is not a list you tick
  by hand.

  Where each piece goes is read from the pack itself rather than guessed at, which matters
  more than it sounds: the tyre set that carries every one of those bikes' wheels is
  described inside its own file exactly like a bike, and filing it under `mods/bikes` on that
  evidence would take the wheels off all 54. A pack the app can't read confidently is left
  exactly as it was — one row, installed whole — rather than split into pieces it would have
  to guess destinations for.

- **A pack you download is shown to you before it installs.** Downloads used to go straight
  to disk, which for a pack meant 3.8 GB of bikes landing without anyone being asked. One
  that turns out to hold several mods now stops and opens the same review sheet a dropped
  file gets. An ordinary single-mod download is untouched — it installs exactly as before,
  with nothing extra to click.

- **The Designer's 3D preview opens fullscreen.** The model sits in a column beside the
  canvas — the right size while you are drawing on it, and far too small when you want to look
  at what you have drawn. The button in its corner fills the window with it, with the same
  tyre, gear and hide toggles it has in the panel; the button again or Escape puts it back.
  The editor is untouched behind it — same sheets, same layers, nothing saved or reloaded to
  take a proper look. Asked for by GalpinMX.

- **Sly** credited on Settings → Supporters.

### Changed

- **`MXB_SAFE_GRAPHICS=1` now works on Windows too.** It takes the GPU out of the app's
  browser, the same lever it already pulled on Linux — the thing to try when a window comes
  up black and stays that way. The app also records how far the page got loading, and which
  graphics settings were in force, so the next report of a blank window can be read straight
  from the log instead of guessed at.

### Fixed

- **A paint that ships a separate file per bike now installs the right one.** Some pages offer
  one download per machine the paint fits — *pitfactory 250f pub* beside *pitfactory 125t pub* —
  and mark **both** as the recommended file. Nothing about that says "different file" to a picker
  built for mirrors, so it took the first one and put the 250's paint in the 125's folder. Those
  pages are now read for what they are: every file is listed rather than folded away, the one for
  the bike you picked is the one flagged, and choosing a different file moves the destination to
  the bike that file is for. One-click installs from Browse follow the same match, so they stop
  quietly grabbing the wrong machine's paint.
- **The review sheet took twenty seconds to open, for anyone with the OEM bikes installed.**
  Every drop reads the bikes already in your folder so it can offer them as destinations, and
  each bike was opened twice over to get its name — 310 ms a bike where 14 ms would do. With
  53 OEM bikes installed that was 18.9 seconds of nothing happening before the sheet drew, on
  every single drop. It is 1.2 seconds now. The same read backs the bike pickers throughout
  the app, so they all get quicker.

- **The 3D viewer no longer hoards a bike's textures each time it redraws one.** Two things
  asking for the same bike at the same moment — a preview panel and a dialog drawing it
  together, or a picker that re-asks before the first answer lands — read and decoded it from
  scratch twice over, and the copy that lost the race left its textures behind with nothing
  able to free them. Three passes over one bike put 200 MB in the texture store and none of
  it came back. Far enough down that road the store starts dropping its oldest textures to
  stay under its ceiling, and the oldest can be the bike you are looking at — which is how
  parts of a bike turn grey for no reason. Two callers that want the same bike now share one
  read: the second waits for the first and takes its answer, so it arrives in milliseconds
  instead of seconds. Found in a player's log.

- **A black window on startup can no longer trap you.** On a cold boot WebView2 sometimes
  takes a long time to draw its first frame — and occasionally never draws one at all. The
  app window appeared anyway, empty and black, and because our title bar is drawn by the
  page there was no close button in it and no title bar to close it from. Alt+F4 only parked
  it in the tray, where the process stayed alive and handed the same dead window back the
  next time you opened the app; Task Manager was the only way out. The window now stays
  hidden until it has actually drawn something, anything that shows it early gets a real
  Windows title bar to close it by, and a window that never drew closes for good rather than
  hiding in the tray. Reported by a player who found it after booting their PC.

## 2026-08-28 — v0.11.1 — Protected model swaps open in 3D

### Fixed

- **Protected model swaps wouldn't open in the 3D viewer.** A model bought from a creator ships
  its mesh sealed, and the viewer handed those bytes straight to the parser — which found no
  mesh header and reported the bike as empty. The result was *"holds no readable mesh"* on a
  model that runs perfectly in game. Bike files are now unwrapped the way gear and paints
  always have been, loose files and packed entries alike.
- **One failure message was blaming cloud sync for everything.** Three unrelated faults reached
  it — a file that never finished downloading, a mesh that didn't decode, and a mesh that read
  but held no parts — and all three sent players hunting through their OneDrive settings. Each
  now says what actually happened, and the failure writes the mesh names, sizes and headers it
  saw to the log, which it never did before.

## 2026-08-27 — v0.11.0 — Pose the rider, and a Designer that handles layers

### Added

- **Pose the rider.** A new **Pose** view in the Studio opens on a preset as it stands — bike,
  model swap, rider, gear and paints — and lets you move the rider's limbs: where the hands sit,
  how far the legs are spread, one leg forward, elbows up, lean in. Quick moves stack, and every
  joint has bend/twist/splay sliders under Torso, Arms, Hands and Legs. Hips, knees, shoulders
  and elbows reach 135°, wrists and collars 70°, the neck and head 45° — enough to fold a leg
  under a bike. The kit on show is the one the Rider tab has, so a look composed next door is the
  look being posed. The pose is remembered per rider profile on this machine, and **Reset**
  returns the model exactly as it was authored.

  **On bike** puts the rider on the machine rather than beside it, worked out rather than
  eyeballed: he settles up the seat towards the tank, leans into the bars, puts both hands on the
  grips — read off the bike's own handlebar, so they land on the bars of whatever is under him —
  and folds his knees round the machine with his boots on the pegs. **Riding position** is
  applied for you the first time a bike appears under an unposed rider, and a bike whose setup
  file names no seat says so on the button rather than guessing a height.

  This reads the skeleton `rider.edf` has carried all along and nobody was using: 98 named bones,
  of which 64 bind the mesh. The file stores no vertex weights — the game rebuilds the binding at
  load — so the app rebuilds it too, from the per-bone boxes the file *does* carry plus the
  distance to the limb each bone actually swings. Helmet, boots and body armour ride along on the
  bones their own `gfx.cfg` names, so the kit follows the pose.

  Preview only, deliberately: MX Bikes takes a rider's posture from its riding style, an
  animation set in `mods/rider/animations`, and nothing here writes to the game.

- **Take hold of the rider and move him.** The Pose view puts a dot on each of the rider's joints
  in the 3D preview — head, back, shoulders, elbows, hands, hips and feet. Grab one and the limb
  swings to follow the cursor the way it does in Pivot: the joint above the dot you are holding is
  the one that turns, so pulling a hand bends the forearm about the elbow and pulling a foot bends
  the shin about the knee. A drag turns in the plane you are looking at, so orbit the camera to
  reach the other way. Push a joint past its stop and it comes to rest on the way to the cursor
  rather than snapping somewhere else, and dragging back to where you started returns the model
  exactly as it was authored. A drag moves at half the cursor's pace, and finer with Shift held.

  A drag writes the same pose the sliders do, so the two mix freely and quick moves still stack on
  top. The sliders are still there for the two things a drag can't say — twist about a bone's own
  length, and an exact number — but the groups start closed now, since the dots are the way in.

- **The Pose tab can take a photograph.** Five backdrops to stand a rider against — studio,
  white, daylight, sunset and dusk, each with its own light and ground — a clean frame that
  hides the grab dots and the on-canvas panels, and a Save photo button that writes a PNG at
  twice the size of the panel it was framed in. Open the preview full screen first for a
  bigger one. Nothing is downloaded for any of it.

- **Mirror a layer to the other side of the bike.** Place a decal on the right shroud, hit
  Mirror, and a copy lands at the same spot on the left one. The place is worked out from the
  model rather than by flipping the sheet — the two flanks are unwrapped wherever the modeller
  put them, so flipping the square lands artwork on the wrong panel about as often as not.
  The copy stays **linked**: move, recolour, retype or reshape the original and it follows,
  until you unlink it.
  - It says no rather than guessing, and says which no it is: both flanks already sharing that
    part of the sheet (so it's on both sides already), a spot on the bike's centre line, a
    part of the model with nothing at its reflection, or no model loaded at all.
  - Where the far side isn't unwrapped as a true reflection, the placement is still made and
    flagged as close rather than exact.

- **The layer handling that was missing.** Duplicate (⌘D), copy and paste (⌘C/⌘V, across
  sheets too), Delete, and arrow-key nudging — one pixel, or ten with Shift.

- **Several layers at once.** Shift-click to add, drag over empty canvas to lasso, ⌘A for the
  lot. Group them with ⌘G and they move, scale and clip as one; Alt-click reaches inside a
  group for a single layer.

- **Snapping while dragging.** Layers catch on the sheet's centre lines and edges, on the box
  of whatever part they're clipped to, and on each other's edges and middles, with a line drawn
  to show what was caught. Hold Alt to place freely.

- **Flip a layer** left-to-right or top-to-bottom, from the inspector or the new right-click
  menu on the canvas.

- **Type a position and size.** X, Y, size and angle now have boxes as well as sliders, and
  they track the drag — placing a plate number no longer means nudging it by eye.

- **Bikes render with their wheels on.** The 3D preview drew the frame, the forks, the
  swingarm and the bars, then stopped — every bike stood on bare fork tips and a swingarm
  stub. The wheels were never in the bike's mesh to begin with: a bike's `gfx.cfg` names a
  tyres mod (`tyres = oem_mx`), the wheel meshes live in that mod, and the axle points they
  hang off have been sitting in the bike's `.geom` all along. Both are read now, so the front
  wheel sits on the fork and the rear on the swingarm, wearing the rim, disc, sprocket and
  tyre they ship with.
  - **A livery that paints the wheels finally shows it.** An OEM bike's stock livery replaces
    the wheels and the chain and nothing else, so picking it changed nothing on screen — and
    the app said so, in a note apologising for the parts it couldn't draw. Those sheets land
    on real parts now.
  - The chain is still left off. It ships as a straight template strip that the game bends
    onto the sprockets as it runs, and drawn where it sits it is a bar standing out of the
    rear wheel.
  - A bike whose tyres mod isn't installed — or whose `.geom` names no axles — renders
    exactly as it did before.

- **Pick which tyres a bike is previewed on.** A bike's `gfx.cfg` names exactly one tyre
  pack, so seeing it on another was impossible — the preview fitted what the file said and
  that was that. A **Tyres** picker now sits beside the livery one in all three previews (the
  Viewer, the Rider tab and the Designer), listing what's installed under `mods/tyres`. It
  substitutes the name the wheels are looked up under and nothing else: no file is renamed,
  no mod is touched, and the bike's own `gfx.cfg` still reads exactly as the game reads it.
  The choice is remembered, and it's one choice — pick it in the Viewer and the Designer
  agrees. Picking a pack that isn't installed leaves the bike on its own rather than taking
  its wheels off.

- **Stand a bike the way you want to see it.** The 3D preview drew every bike in the frame it
  was *authored* in, which is not a stance it ever holds on the ground — a `.geom` carries no
  suspension travel at all, and ride height falls out of physics the viewer doesn't run. So
  bikes stood with the shock apparently collapsed and the rear wheel riding high. The preview
  now knows the bike's own joints and lets you move them: **Rear** swings the swingarm about
  its pivot, **Front** slides the fork up its own raked axis, **Steering** turns the bars and
  the front wheel with them, all in millimetres and degrees of the real thing.
  - **Level wheels** solves the rear for you — both tyres touching the same ground, measured
    at the contact patches rather than the axles, since a 21" front and a 19" rear aren't level
    when their axles are. A bike wearing wheels is drawn that way to begin with, so it stands
    right without anyone touching a slider; **Reset** puts it back as authored.
  - The panel is in the expanded preview and the full-screen viewer. A bike whose `.geom`
    names no mounts has no joints to move and renders exactly as it did before.

- **The bike's pose panel, in the Rider tab.** Rear, Front, Steering and Level wheels were in
  the library's viewer and the expanded preview only; the tab where a look is actually built
  now carries them too, in the panel beside the pickers.

- **The bike now stands next to the rider in the Studio preview.** The 3D panel in Studio →
  Rider only ever drew the rider, so the bike half of a look — its livery and its model swap —
  was invisible until you were in-game. The panel now draws both in one scene, at their real
  sizes, and the Rider tab gains a bike picker with the livery and model-swap slots beside it.
  A preset opened with "View in Rider" brings its bike along, so it arrives fully dressed.
  The Bike / Rider / Both toggle picks what's on screen; either half stays up while the other
  one re-reads, and a bike that won't resolve says so instead of quietly leaving the rider alone.

- **Move the bike and the rider around in the Rider tab.** The pair stood where the viewer put
  them — shoulder to shoulder, a fixed gap apart — which is the one arrangement nobody was
  composing for. A **Placement** panel now moves either model: side, up, forward and turn, in
  metres and degrees, so the rider can stand at the bike's shoulder, sit on it, or face the
  camera with the bike behind them. **Reset** puts the pair back the way it opened.

- **A 3D preview you can drag wider.** The Rider tab's preview was a fixed 420px onto a bike
  and a rider side by side. Drag the handle on its left edge to give it as much of the tab as
  you want — double-click to put it back — and the width is remembered per machine.

- **A bike with no wheels to solve against now stands on its suspension.** "Level wheels"
  needs wheel meshes and axles to measure against; a model that ships neither fell back to the
  authored frame, which carries no suspension travel at all — so the bike stood with its shock
  apparently collapsed. The rear now defaults to 140 mm of drop instead. Bikes the solve *can*
  answer for are unaffected, and **Reset** still puts a bike back exactly as authored.

- **Move a model swap to another bike, or delete it.** Every model set now carries its own
  menu, in the Locker and on the Library's bike cards alike. **Move** asks which bike to send it
  to and, when the model owns liveries, which of those travel with it — off by default, because
  a paint is drawn for one bike's layout and rarely fits another; anything left behind stays put
  rather than being thrown away. **Delete** sends the set to the Trash, so a model you can't
  download again is recoverable, and leaves the bike's liveries alone. Neither is offered for
  the model currently on the bike: its files are loose at the bike root, so moving them would
  take the bike's live model out from under it — switch to another model first.

- **View a model swap in 3D straight from the Library.** Each variant in a bike card's model
  list now carries its own **View 3D**, drawing the bike as that swap would leave it — the
  same preview the Locker offers, without having to go there to find it. Nothing on disk
  moves. Sets with no mesh have nothing to draw and don't offer it.

- **See a bike's model swaps without leaving the Library.** A bike card now carries a
  **models** badge when there is more than one model set installed, and opening it lists them
  in place — the active one ticked, an incomplete set flagged, a "no model" set marked, and a
  file count for the rest. It reads the same vocabulary as the Locker, so a variant looks the
  same wherever you meet it. Deliberately read-only: the Locker stays the one place that moves
  files, so two views can never disagree about which model is live.

### Changed

- **Models reach the 3D view without being spelled out as text.** A mesh's vertices used to
  cross to the viewer as JSON numbers — 5.9 MB of digits for a small bike, and every one of
  them parsed back into a number on arrival. They travel as their own bytes now: **the app
  spends 12.4 ms preparing a bike's mesh instead of 2.2 ms**, and the viewer unpacks it
  **6.8x faster** (31 ms → 4.6 ms), which grows with the model — a detailed bike or a gear
  mesh is several times the size of the one measured. Bikes, rider gear, helmets, the rider
  body and model-swap previews all arrive the same way.

- **A track's 3D view appears about seven times faster.** The fine terrain is a 2048×2048
  grid — four million vertices — and three.js worked out its lighting the general way, by
  walking all 8.4 million triangles and accumulating a normal onto each corner. A height grid
  doesn't need the general way: the ground is a function of x and y, so its slope comes
  straight from the neighbouring samples. Measured on the same mesh, that took building the
  view from 622 ms to 84 ms, with the two agreeing to within 0.02° — the same picture, drawn
  without the wait. Nothing about the terrain's detail changed.

- **Four mods install two at a time instead of one after another.** Downloading was never
  what made a batch slow: a single MediaFire connection measured at 25–34 MB/s, more than a
  typical home line carries, and splitting one file across eight parallel connections was
  worth exactly nothing. What cost time was the line sitting idle between mods, while one
  resolved its link or unpacked. Two now overlap, and the next few links are looked up ahead
  of their turn rather than when their turn arrives.

- **Installing a downloaded mod is faster, and the app stays responsive while it happens.**
  Every byte used to be written to disk three times — the archive, the unpacked copy, then a
  third copy into the mods folder — for files that were deleted moments later. The last of
  those is now a move, so on one drive it costs nothing; a mods folder on a different drive
  falls back to the copy, retries and all. Unpacking also no longer runs on the app's async
  runtime, where a big track pinned a worker for the whole of it. Everything that installs
  from somewhere we don't own — a folder you dropped in — still copies, untouched.

- **MediaFire links resolve about a third of a second quicker.** The app asked MediaFire's
  API for a download link first and scraped the page only if that failed. Across eight real
  tracks the API refused every one, and the scrape rescued all eight — so the first request
  was pure delay. The page is asked first now; the API stays behind it, still the route that
  survives the page being redesigned.

- **Preset bundles, shared files and picked files place the same cheap way downloads do.**
  They all unpack to a folder that is deleted moments later, so their files are moved into
  place rather than copied a second time.

- **A download that goes silent now resumes instead of hanging.** Only the connection was
  given a timeout, so a host that accepted the socket and then stopped sending sat there
  forever: the resume machinery only wakes on an error, and silence never was one. Thirty
  seconds of nothing is now treated as a broken transfer and picked back up where it stalled.
  Uploads are deliberately exempt — their response doesn't arrive until the last byte is sent.

- **The Rider tab's bike picker is searchable.** It was a plain dropdown, which is a long
  scroll past dozens of bikes for a name you already know. It's now the same searchable
  field as the Paint and Model swap slots beside it — type to filter. Unlike those, it
  won't take a name you made up or an empty value, because neither is a bike.

- **The Rider preview starts from the stock model.** With no model swap picked it drew
  whatever swap happened to be on the bike, so the same look rendered differently on
  everyone's machine. It now draws the game's own model unless you pick one — for a bike
  whose files are all packed that was already what you were seeing, so nothing changes there.

### Fixed

- **Opening a bike in 3D was doing half its work for nothing.** Every texture packed inside a
  model was run through a resize on the way in — including the ones that were already the
  size the viewer wants, which is how bike sheets are almost always authored. Resampling a
  1024×1024 sheet to 1024×1024 is pure cost, eight times over on a typical bike. Skipped now,
  the same way loose paints have always skipped it: **opening a bike goes from 201 ms to
  127 ms**, and the sheets are a touch sharper for never having been resampled. Rider gear,
  helmets and model swaps read their textures the same way and all get the same back.

- **A model swap rendered as a plain white bike.** A mesh that ships companion sheets
  (`_n`/`_s`/`_r`) writes a second texture index into each material record, in a field the app
  required to be zero — so every material table was thrown out and every part fell through to
  bare grey. Read back, those indices count a list the app wasn't building either: one that
  includes the companion maps *and* the sheets a mesh declares but never embeds. Both are fixed,
  and a bike whose materials don't use that second slot — every stock bike — is read exactly as
  it was before. The KTM 450's swap goes from nothing bound to all 31 parts on their right
  sheets: the Pro Taper bars, the ARC levers and calipers, the ODI grips, the Hammerhead pedal
  and shifter, and the Polar mount, which is painted by a sheet the mesh never embeds at all.

- **A model swap previewed as a white bike in pieces.** A model set is a mesh and little
  else — the `.geom` that mounts the parts to each other, the `gfx.cfg` and `.hrc`s that say
  which mesh each part uses, and the stock paint all belong to the bike, and on an OEM bike
  they never leave its `.pkz`. The preview skipped that archive the moment the swap brought a
  mesh of its own, so it drew the swap's `model.edf` and nothing else: every part stacked at
  the origin with no texture on any of it. The packed bike now goes underneath every preview,
  with the loose files over it and the swap's over those — the order the game itself reads a
  bike in. The same skip was on the ordinary load path, so an extracted bike whose `.geom`
  stayed behind in its archive rendered unassembled too, swap or no swap.

- **A model swap could carry off the bike's own setup files.** A variant folder holding copies
  of the `.hrc`s, `.cfg` or `.geom` — with no mesh of its own — made the swapper treat those
  files as the model's, so they were parked along with it and the bike was left a mesh with
  nothing to assemble or texture it. They're the bike's, never a model's; only a variant that
  actually brings its own replacement displaces them now. Bikes already recorded that way are
  read correctly without anything having to be repaired on disk.

- **A packed mod with a version in its name told the Designer nothing.** A model installed as
  an archive is found by the `<Model>.pkz` sitting where its folder would be — and that name
  was built by replacing the model's file extension, which a name like `Fox Instinct 2.0 by
  Aeffertz` appears to have. The app went looking for `Fox Instinct 2.pkz`, a file nobody has.
  So a packed bike, helmet or boot whose name carries a version number offered no sheet names
  in the Designer: no "expected names" line, nothing for **Create the sheets this model asks
  for** to create, and no suggested name on a blank sheet — and a sheet named by guesswork
  paints nothing, which is only discovered in game. That boots mod now offers `fox` and
  `fox_n`, as it always should have. The same lookup answers whether a bike exists at all when
  it's installed as a bare `.pkz`, so a model-swap preview for one resolves too.

- **A rider kit or a pair of gloves had no sheet names to start from.** `Rider+` and
  `Rider+RolledUp` ship their `paints/` and `gloves/` folders empty on purpose — the kits
  installed under the stock rider are the ones meant to be worn on them, which is already how
  the preview dresses one. The Designer didn't know that, so painting for either profile began
  with an empty expected-names line and nothing to create sheets from, and gloves had no source
  of names at all. Both now read the stock profile's paints: `rider`, `rider_n`, `rider_r` for
  a kit, `gloves`, `gloves_n`, `gloves_r` for gloves.

- **Picking a rider profile could hang the Designer for a minute and a half.** With no paints
  of its own to read, the app fell back to walking the profile's mesh for texture names — and
  those two files are 67 MB each. Where iCloud or OneDrive had evicted them, asking what a
  profile expects quietly kicked off a 134 MB download and answered 84 seconds later. Sheet
  names are a convenience; an evicted mesh is now left alone and the paints answer instead, in
  about a tenth of a second. The preview still fetches the model when it draws it, where the
  wait buys a picture.

### Removed

- **The second "Goggles" destination.** The Studio offered goggles twice — the pair bought with
  a helmet, and a pair shipped with the rider profile — and two buttons with the same word on
  them is a coin toss over which folder a paint lands in. The helmet's is the one anybody means:
  it's where a goggle mod installs and where every goggle paint in the shop is filed. Gloves,
  which have no twin, are untouched.

## 2026-08-26 — v0.10.2 — Liveries that belong to a model, and a Windows that starts

### Added

- **A model swap can own its liveries.** MX Bikes gives a bike one flat `paints/` folder and
  knows nothing about model swaps, so a Yami mesh running on a KTM offered every KTM livery
  alongside the Yami ones — a long list where most entries were drawn for a mesh that isn't
  on the bike. Each model in the Locker now has a palette button: tick the liveries drawn for
  it and they become the only ones it offers. A livery belonging to a model that isn't on the
  bike is moved out of `paints/`, so **MX Bikes' own paint picker is filtered too**, not just
  the app's. A livery left unticked by every model belongs to none and stays available under
  all of them — so a bike nobody has assigned anything on behaves exactly as before.
  - A livery can be ticked under several models at once. Ownership is recorded rather than
    filed, so that costs no second copy of the file.
  - "Stock" — the model inside the bike's own `.pkz`, which never has a folder — can own
    liveries like any other model. That's what puts a KTM's own liveries on the KTM.
  - The Presets livery dropdown now offers only the liveries that suit the model the preset
    selects, so a preset pairs a model with a livery drawn for it.

- **A Locker repair warning can be dismissed.** The banner for a bike whose setup files an
  old swap moved away sat at the top of the Locker with no way to put it down, so anyone who
  had decided to leave that bike alone read the same three lines every visit. Each one now
  carries a ✕. Hiding is remembered per bike *and* per set of missing files, so the same bike
  breaking a different way still speaks up, and a bike you repair — then break again later —
  warns afresh rather than staying quietly hidden.

## 2026-08-22

### Fixed

- **Liveries that came in with a model pack were invisible.** A model swap that shipped its
  own `paints/` folder left its liveries inside the swap folder once the app filed it away —
  somewhere the game never reads and no scan of ours ever looked. They were installed,
  unusable and unlistable. Opening that model's livery picker now adopts them as its own,
  which is also what makes them work.

- **A livery inside a model swap was filed under the wrong owner.** The Library attributed it
  to the swap folder rather than to the bike, so it landed in a bucket no bike id ever
  matched — and a preset share code built from that bike silently shipped without the livery.

- **MXB App wouldn't start at all on a freshly installed Windows,** closing the moment it
  launched with "the application was unable to start correctly (0xc000007b)" — no window, no
  log, nothing to send in. The app needs Microsoft's Visual C++ 2015–2022 (x64) runtime and
  has since v0.3.2; Windows doesn't ship it, but some other game nearly always installs it
  first, so the gap only shows on a PC that has just been reset. It fails inside Windows'
  loader, before a line of the app's own code runs, which is why the runtime check the app
  already carried could never fire — it was on the wrong side of the door. The installer now
  checks for that runtime and puts it in before it writes the app, and tells you which one is
  missing if it can't.

- **A `msvcr90.dll` in the game folder that the app wouldn't remove is no longer a silent
  crash.** A loose VC9 CRT beside `mxbikes.exe` aborts the game with *"R6034 — An application
  has made an attempt to load the C runtime library incorrectly"* the moment anything
  plain-imports it, and v0.10.1 began taking back the copies this app itself planted. It only
  ever deletes a file whose bytes match a Visual C++ 2008 assembly already on the PC, which is
  what stops it reaching for somebody else's file — but everything it declined to touch it
  swallowed, in three cases that all end with a dead game and no explanation: a copy that came
  from somewhere else (a mod archive extracted into the game folder is the reported one), a PC
  with no VC90 installed at all, where nothing can ever match and even our own copy is
  stranded, and a file the running game is holding open.

- **The app now says so, and offers the fix.** A file it won't delete on its own gets a red
  bar naming it, and a button that renames it to `msvcr90.dll.disabled` — Windows resolves an
  import by exact filename, so the rename is what defuses it, and a file somebody put there on
  purpose survives the decision. Automatic removal is unchanged: still only ever a copy this
  app can prove it made. The press is what settles provenance for everything else. When the
  game is holding the file, the bar says to close it first rather than failing at a button.

- **"Repair runtimes" reports the same thing**, so a repair that installed everything and still
  found the reason the game won't start says that instead of "everything was already in place".

- **An install blocked by antivirus reported a bare "os error 2".** When a security product
  blocks a freshly downloaded mod file in the temp folder, the app's check for it asked the
  wrong question — it tested only whether the file still had a directory entry, which a
  scanner holding the *contents* leaves untouched. The advice written for exactly this case
  never fired, and the install failed with a raw path and an error number that reads as if
  the mod were broken. The check now tries to read the file the same way the copy does, so a
  blocked install names the file, says whether it was removed or locked, and points at the
  folder to add an exclusion for.

- **A share code could point outside the mods folder.** Every path a preset or file-share
  code carries is joined onto your mods root on import, and the first one picks the type
  folder outright — so a code written by hand with `../` in it could write into the game
  folder itself rather than into `mods/`. Nothing this app has ever produced looks like that,
  but a code arrives as text from someone else, so every path is now checked when the code is
  decoded and a bad one is refused at the door rather than failing partway through an install.
  Zip extraction is swept for links that point out of the staging folder — the same sweep 7z
  and rar archives already got — and a filename handed over by a remote server can no longer
  name the staging folder's parent.

- **Paint sync published the wrong bike's livery.** Liveries were matched by filename alone,
  so a rider with `Race.pnt` on two bikes published whichever the folder walk reached first —
  and the file carried that bike's install path, so everyone on the grid saw it land on the
  wrong bike as well. A livery is now resolved under the bike that actually wears it, and a
  livery missing from that bike is reported as missing rather than borrowed from another one.
  The same mismatch made the live-reload watcher watch another bike's file, so a paint edited
  mid-session could refresh late or not at all.

- **Helmet, goggle, boot and protection paints were never shared.** Gear paints that sit
  inside their model's folder were being folded into that folder — correct for a preset zip,
  which carries the folder whole, but a publish uploads paint files one at a time and skips
  folders, so those paints silently went nowhere. Gear paints now publish alongside bike
  liveries; preset bundles still pack the folder once.

## 2026-08-21 — v0.10.1 — Mods you deleted, remembered — and a crash we caused, undone

### Added
- **The Library remembers what you used to have installed.** It only ever showed what was on
  disk right now, so deleting a track erased every trace that it existed — and months later
  there was no way to work out what it had been called. A new **Removed** toggle in the
  Library toolbar shows what the folder used to hold, with each mod's name, author, location,
  length and its thumbnail, all captured while it was still installed. Covers everything that
  was ever in the folder, however it got there: tracks you built yourself and copied in by
  hand are remembered exactly like ones the app downloaded. Where the app was the one that
  fetched it, the row offers to download it again.
- Mods disabled in Manage are listed separately as **Parked by Manage**, so a track that has
  merely been switched off is never mistaken for one that was deleted.
- **Restore puts a deleted mod back.** When the app was the one that removed it, it now notes
  where the Trash put the files, so the row can move them back where they came from. Refuses
  rather than overwrites if something is installed there again.
- **"Find it again" searches every source at once** — mxb-mods and the Shop together — using
  the remembered name, and a result opens straight on its mod page. Sources live in one list,
  so a new one added later shows up here without another button.

- **A paint saved on disk shows up in the running game.** The game reads your look once,
  when the profile loads, so painting used to mean save, alt-tab, reselect your profile,
  look, repeat — and mid-session there was no way to see a change at all. The app now
  watches the `.pnt` files the rider is actually wearing (the bike's paint and font, and
  every piece of gear) and, when one is rewritten, re-runs the game's own look loader in
  place. Same call the Locker and presets already make, gated on the same **Instant
  refresh** setting, so there is nothing new to switch on.
- **Paints that arrive mid-session are applied without a rejoin.** Paint sync already
  installed other riders' liveries while you rode and then left them sitting on disk until
  the next session. They now go into the running game the moment they land.
- Three new supporters credited in Settings → Supporters: RodaksRevivalYT | Black Rifle,
  MintyFlow and Thomas.

- **Share logs.** Settings → Logs already named all three log sets and saved them into one
  zip; the file still had to be got to whoever asked, which is where "send me your logs"
  usually stalls — a save dialog, then a file to find, then somewhere to upload it. **Share
  logs** packs the same archive and uploads it through the same host a shared track goes out
  on, then puts the direct link on the clipboard and leaves it on screen with a Copy button.
  What goes in is what **Save logs…** already packed: the three log sets and the
  `summary.txt` header (app version, OS, game, folders, and what was collected) — never the
  config file, which holds session cookies and shop credentials. The link is public to
  anyone holding it, and the page says so under the field. A bundle big enough to be sliced
  comes back as a numbered list of parts rather than a first link that loses the rest.
- **`summary.txt` now names the installed FrostMod build**, in the saved zip as well as the
  shared one. The loader's log is in the archive and "which build wrote it" is the first
  question anyone reading it has; `version.txt` itself stays out, being one of the files we
  put in that folder ourselves.

- **The app records how the game ended, not just that it ended.** Until now the only thing
  watching MX Bikes was a process-table poll, which can say the game is gone and nothing
  else — a clean quit and a crash on the loading screen looked identical in the log. A
  handle is now held on the running game, so its exit code and true session length survive
  it: a clean quit logs as one, and a crash logs `[session] game CRASHED after 4.1s` with
  the exception named. `STATUS_IN_PAGE_ERROR` is called out by name, because that is what a
  file the game had mapped but could not read looks like.
- **A warning when the mods folder isn't really on disk.** OneDrive, Dropbox and iCloud can
  leave a file looking completely ordinary while its contents still live on a server. MX
  Bikes reads the mods tree during the load screen, memory-mapped, so a placeholder whose
  fetch is slow or refused surfaces there as a crash with nothing in any log to explain it.
  The app now checks the tree when a session starts and names the count, the provider and a
  few of the files. It only ever reads attributes — never opens a placeholder, which is what
  would trigger a download.
- **Bikes you no longer ride can be removed from the Presets picker.** The Bike list is what
  your profile carries, not what's installed — the game adds a column for every bike you have
  ever sat on and never takes one out, so bikes whose mod is long gone kept filling the list
  with nothing in the Library to uninstall. Each row now has a trash can that clears that bike
  and the look saved for it out of `profile.ini`, with the previous file kept beside it as
  `profile.ini.bak`. Nothing installed is deleted, and riding that bike again adds it back.

### Changed
- The two bootstrap scripts are rendered and parsed by PowerShell in CI. They run in exactly one
  place — as user-data on a Windows instance with no console, where every failure path destroys
  the evidence — and they are assembled by string interpolation, so a mis-escaped backtick is a
  broken build nobody can see. A stage the control plane would reject is caught there too.

- The supporters list now renders in the order `supporters.json` is written in, rather than
  alphabetically within each tier — the file is hand-edited, so its order is a decision.

- "Repair runtimes" no longer offers to put `msvcr90.dll` where the game looks for it, because
  there is no such place — nothing app-local short of a full private assembly can satisfy the
  VC9 CRT. It installs the runtimes this PC is short of, both architectures, and clears out
  what older versions of this app left behind. Plugins with a plain `MSVCR90.dll` import go
  back to reporting "MSVCR90.dll was not found"; they were never actually fixed, only given a
  different error.

- Starting FrostMod is logged on Windows, on success and on failure, as it already was on
  Linux and macOS — the platform nearly every report comes from was the one saying nothing.

### Fixed
- **The Library no longer loses the name and picture of a mod that is merely offloaded.**
  A `.pkz` whose bytes live in iCloud or OneDrive reads as an empty archive, so its details
  came back blank. They are now recognised and left for a moment when the file is really
  there. macOS gained the offloaded-file check it previously only had on Windows, which also
  makes the existing "your mods aren't really on disk" warning work there.
- **Uninstalling a mod stored in iCloud no longer fails on macOS.** Deleting went through
  Finder, which refuses a file iCloud has offloaded — *"the item needs to be downloaded"* —
  so with a mods folder under `Documents` and most of it offloaded, uninstall failed on
  nearly every mod. It now goes through `NSFileManager` instead, which handles an offloaded
  file without downloading it first and still puts the mod in the Trash, recoverable.

- **One stuck file could hang a build indefinitely.** Each bike now gets a download budget
  scaled to its own size — the time 100 KB/s would need, and never less than five minutes —
  alongside a stall detector, so a transfer that stops sending costs that one bike rather than
  the whole machine. `--retry` never helped: a connection that stays open and goes quiet is not
  a failure it can see. The flat five-minute cap this started as would have been its own bug —
  the pack's two biggest bikes are 184 MB, so the slower the instance, the more certain it was
  to drop exactly the OEM bikes somebody built the server for.
- **A bike that misses gets a second pass**, and a build that still comes up short records which
  ones went missing instead of reporting the same "installed" as a complete build.
- **A build says how far through the bikes it is.** The step was announced once and then went
  silent for the length of a four gigabyte download, which is indistinguishable from having
  hung — and for three quarters of an hour, it was.

- **MX Bikes crashed with "R6034 — An application has made an attempt to load the C runtime
  library incorrectly", and this app was the cause.** Since v0.9.2 the FrostMod status poll
  copied `msvcr90.dll` out of `WinSxS` into the game folder on every start, meaning to serve
  the plugins with a plain `MSVCR90.dll` import that the redistributable strands. The
  reasoning was that a loose DLL is invisible to side-by-side binding and so could only ever
  help those plugins. Half right, and the wrong half mattered: the VC9 CRT polices this
  itself. `msvcr90.dll` checks at load time that it was resolved through a
  `Microsoft.VC90.CRT` activation context, and a loose copy beside the exe is by definition
  outside one, so it refuses to start and takes the process down with it. The copy was
  therefore never once useful — a plugin carrying a VC90 manifest resolves out of `WinSxS`
  and never looks at it, and a plugin without one finds it and dies. We had turned a plugin
  that quietly failed to load into a modal that killed the game.
- **The app now removes the copy it made.** Deleting the code that placed it does nothing for
  the players already carrying one, so the same poll that used to lay the file down now takes
  it away, and "Repair runtimes" does too. It only ever deletes a `msvcr90.dll` whose bytes
  match a VC90 assembly on this PC — that's where ours came from, and it's what stops us
  reaching for a file somebody else put there on purpose. A `Microsoft.VC90.CRT` folder beside
  the exe is left strictly alone: that arrangement is a real side-by-side identity, it
  satisfies the CRT's check, and it works. If the game is open and holding the file, the next
  start tries again.
- **A loose `msvcr90.dll` no longer counts as "VC90 is present".** It isn't a route to the
  CRT, and counting it let a file we ourselves planted quietly satisfy the check that should
  have been reporting the machine had no runtime at all.

- **Steam's own runtime no longer reports as suspicious.** `tier0_s64.dll` and
  `vstdlib_s64.dll` are loaded into every Steam game from the Steam install, which is
  neither the game folder nor the system folder, so every scan on every machine ended with
  two Suspect findings against a rule list holding no signatures. Two false positives on
  every single run is how people learn to ignore a verdict.
- **Log timestamps are local time.** They were UTC while FrostMod's log is local, so reading
  the two side by side meant holding a timezone offset in your head, and support threads
  were getting it wrong.
- **Opening a mod no longer dead-ends on a Cloudflare refusal.** mxb-mods.com guards its
  rendered pages far more tightly than its JSON API, so the catalog could browse fine while a
  single mod came back "refused the request (403)". The fallback that exists to rescue that
  couldn't: it asked the browser to `fetch()` the page, and a `fetch()` of a challenged URL is
  answered with the check itself — only a navigation clears it. The hidden window now navigates
  to the page and reads it, and the HTTP client asks for a page the way a browser does rather
  than as if a script wanted JSON.
- **The hidden mxb-mods.com window no longer reports itself ready while still on the check.**
  It only asked whether script could run, which is just as true on Cloudflare's "Just a
  moment…" page, so requests were sent from the interstitial and refused.
- **The mod page's error now has the Retry button it tells you to hit**, and says so in your
  own language instead of English.

- **The in-game overlay opens where you can see it.** Once MX Bikes was minimized — which
  exclusive fullscreen does the moment the overlay takes focus — the hotkey placed the
  overlay ~32,000px off the left of the desktop: shown, focused, and invisible, so it read
  as a hotkey that did nothing, and it took focus off the game on its way. A minimized game
  no longer contributes a position, and the overlay is kept inside the bounds of whichever
  monitor the game is on.
- **FrostMod is re-armed when the game restarts.** It was only ever started automatically at
  app launch, so a second race in one sitting ran without it — no live reloads, no model
  swaps, no indication anything was different. The app now notices the game starting,
  whether that came from the Play button, Steam or the desktop.
- **The FrostMod pill says when FrostMod isn't reaching the game.** "Running" only ever meant
  the launcher was up. When the game runs as administrator and MXB App doesn't, FrostMod
  can't get into it at all — no in-game pill — and the app reported it as running the whole
  time. That case is now named, with both ways out of it (run the game without administrator,
  or run MXB App with it).

## 2026-08-18 — v0.10.0 — A Designer that sets itself up, a Downloads page, and tracks in 3D

The first full release since v0.9.1. It folds in everything the v0.9.2 betas carried, so
the terrain viewer, the voice device settings and the rest of that line are all in here.

Worth knowing: **voice chat still doesn't transmit** — this is the device half (mic, output,
levels and the key that opens the mic), with test buttons that work. The codec and the voice
room are still to come, and the Settings section says so. Terrain is read from the game's own
height file and checked against four published tracks, not every track there is; if one comes
out looking nothing like the track you ride, name it in the report.

### Added
- **The Designer sets up its own sheets.** Create the sheets a model asks for in one click,
  with ＋ buttons beside Sheets and Layers. The model's own mesh is asked what it draws, so an
  OEM bike's plastics are on the list instead of only its wheels, and picking a model dropped
  from 19s to 0.6s.
- **A Stock texture underlay** draws the bike's own artwork — the plastics embedded in an OEM
  model — beneath the UV map, so the one sheet with nothing to trace finally has something under
  it.
- **The sheet says where you are.** Hovering names the part, its flank (left or right), and
  whether you're over a face you'll see or an underside you won't; the spot under the pointer
  lights up on the 3D model. Where a bike unwraps both flanks onto one island it says so, with
  the left washed warm and the right cool.
- **Double-click a part to fill the view with it**, rather than aiming at it by wheel and drag.
- **Rectangles, ellipses and lines are editable layers** now, not flattened pixels — each lands selected with handles and stays resizable, its colour, fill-or-outline and pen width still editable.
- **Undo covers the whole editor** — adding, moving, scaling, rotating and deleting layers and
  sheets are all on one timeline, not just the last brush stroke — and **the bucket fills the UV triangle under the press** rather than the whole mesh group, which was flooding panels the press never pointed at. Right-click fills the whole island.
- **The 3D viewer reloads a paint that changes on disk**: re-save, and the model re-dresses
  itself without closing the dialog. Preview a model swap before you switch to it, and take a
  helmet off the rider to fill the frame with a **Gear only** toggle.
- **A Downloads page** — everything you've installed, newest first, grouped by day, with where
  each one landed and which mirror served it, searchable by name, destination or host.
- **Failed downloads are kept** with their error and retry in place through the same queue, and
  a **"Recently added" sort** in the library covers everything already on disk.
- **The download queue opens** into a panel listing the transfer in progress and everything
  behind it, and **any download can be cancelled** — one waiting simply leaves, the one in
  flight is stopped mid-transfer and its partial file cleaned up.
- **See a track's terrain in 3D.** The viewer reads the heightfield out of a track and draws the
  ground, coloured by the surfaces the track names and lit by its own hollows, from the library
  detail view next to View in 3D.
- **Share any track or paint with a code.** Sharing was a preset's privilege; now anything the
  Library lists goes into a code with **Share**, or several at once with **Select**. The other
  end is **Import → Paste a share code…**, and files land back in the folders the sender had them
  in.
- **FrostMod installs and runs on Linux and macOS** — in the game's Proton prefix on Linux, in
  the CrossOver/Whisky bottle on macOS. Reload works from outside the prefix or bottle (a polled
  command file; needs FrostMod v0.13.0 or newer), and the FrostMod Settings section and log row
  now appear on both.
- **"Repair runtimes" in Settings** installs every Visual C++ runtime the PC is short of — both
  32- and 64-bit — and puts `msvcr90.dll` where the game looks for it, elevating when the game
  lives under Program Files. It's always available rather than gated on a detected fault, and
  hands over download links for anything it couldn't finish.
- **Voice chat settings** — pick the microphone you're heard through and the headset everyone
  else comes out of, with a live meter and a test tone, plus a **push-to-talk** key that works
  while the game holds focus and a **toggle-to-talk** mode with a live Mic-open indicator.
- **Your logs, in Settings → Logs.** All three log sets named on one page, with how many files
  and how old the newest is; **Open folder** and **Save logs…** into a single zip that never
  carries the settings file.
- **Mod cards carry a byline**, so two versions of a track are told apart without opening both.
- **Qwest and Kelso** credited on Settings → Supporters.

### Changed
- **Downloads is now part of the Library** — an expandable group under it in the sidebar rather
  than a tab beside it. A failed download still shows its count on the Library row while the
  group is shut.
- **The install picker shows every download**, the recommended one preselected, dedicated-server
  builds badged *Server* and folded under a disclosure rather than dropped. The mirror list opens
  on more than one row, each with the author's own name for the file.
- **The mirrors hint line is gone** from the download dialog — the list already reads as a list
  of the same file.
- **Settings shows one section at a time**, with the left nav grouped into Setup, App, Advanced
  and About.
- **The UV map is on by default**, "Start from a paint…" is offered only while the canvas is
  empty, the sheet list scrolls, and Add image / Add text moved down beside the drawing tools.
- **Back to the game's own model in one click** — every bike gets a **Stock** row in the Locker,
  and choosing it files the loose model away (never deletes) along with the setup files a swap
  brought with it.
- **The ReShade card takes a folder of your own** and names where it looked, kept separate from
  the game folder.
- **The process is called "MXB App"** in Activity Monitor and Task Manager, not the name of the
  Rust crate behind it.

### Fixed
- Quick install queues the whole selection the moment you click — each row marked *Preparing* —
  and names any mod it skips rather than reporting a bare count.
- **MediaFire** resolves through its own API instead of the shape of its page; folder links
  install, and a removed, password-protected, taken-down or bandwidth-exhausted file is each
  named with what to do about it.
- **Double-click to focus a part works**, recognised from the presses themselves rather than a
  `dblclick` WebKit won't deliver under pointer capture.
- A dedicated-server build is no longer installed as if it were the mod, and quick install stops
  guessing on a mod that offers nothing but server files.
- **The 2D sheet is shown the right way up.** It was displayed upside down against the template painters work from — the forks landing top-left where the template has them bottom-left. The flip is the view's alone, so a paint loaded and saved back is byte-identical, and a decal placed upright now lands upright on the bike.
- **Designer:** a paint no longer ships blank sheets — which removed the bike's own normal and
  roughness maps and ran to 350 MB — and blank companion maps aren't offered for creation; a
  collapsed UV triangle no longer answers for the whole sheet; one junk vertex can't switch
  left/right off for a bike; the flank named is the right one; a bike loaded without its `.geom`
  gets no invented sides; a bike archive with no mesh fails instead of loading its stand-in; the
  empty-canvas nag is gone.
- **Gear:** a packaged mod bought from the shop no longer lands a folder too deep — and the Rider
  tab offers to raise ones already buried — and a one-piece helmet or boot renders at all, and
  upright.
- **Importing a full bundle fills the gaps** rather than overwriting mods you already have.
- **Terrain** is read signed (no eleven-metre wall below the datum), drawn the right way round
  rather than mirrored, at roughly four times the detail, with the blind heightfield probe and
  the relief exaggeration both corrected.
- **The AppImage no longer ships its own libwayland** — the cause of the SteamOS white screen —
  and the XWayland workaround that never ran is dropped.
- **Missing-runtime checks:** the MSVCR90 side-by-side case gets a `msvcr90.dll` beside the game
  executable, a game folder carrying its own CRT is no longer called broken, and
  `vcruntime140_1.dll` is now probed.
- **Nothing downloads without a ceiling:** a thumbnail is refused above 32 MB and an embedded
  texture is only decompressed as far as it claims to go, so neither a card image nor a scanned
  model record can pull unbounded memory.

### Notes
- Voice is **off until turned on** — a feature that opens a microphone shouldn't be discovered by
  accident — and every global shortcut is now rebound from one place.
- Buy Me a Coffee donations post to the Discord for money-in events only, carrying a name and
  their note and nothing else — no amount, no email.
- Audio comes from `cpal` pinned to 0.15; the Linux build and CI install `libasound2-dev`.

## Unannounced — server provisioning and paint publishing

Also kept out of the release notes: both need an account on the invite-only control plane, so
these fold into the notes of whichever release opens enrollment up. They join the servers and
paint-sync work described further below.

### Added
- **Servers launch from a prebuilt image.** Every server used to download and install the same
  6 GB — the game, then the whole bike pack — which was the entire wait. That happens once now,
  into a machine image, and each new server writes its own config and starts: two minutes instead
  of fifteen. Building the image is a one-off `POST /v1/images/build`.

### Fixed
- **The idle sweep no longer destroys the machine building the server image.** Builders were left
  out of the query that lists known instances, so the next check terminated them as untracked
  within five minutes of launch. They are listed and skipped at the idle check now, and a build
  whose machine disappears clears itself instead of blocking every later build.
- **A provisioned server can see the bikes it was given.** The pack was downloaded into the game
  folder, but MX Bikes reads mods from PiBoSo's user folder — the files were on disk the whole
  time and the game was never looking there. They now install where the game reads, with the game
  folder linked to the same content.
- **Paints larger than 32 MB no longer fail a publish.** A loadout is checked as a whole, so one
  4K livery meant publishing nothing and looking default to everyone; the limit is now 192 MB and
  anything still over it is left behind and said out loud. Only publishable slots are sent, one
  paint per slot, and a refused publish now carries the control plane's reason.

## Unannounced — a debugger can't ride along

Left out of the release notes on purpose: a hardening measure advertised is a hardening
measure a reverse engineer knows to look for and patch out first. It folds into whichever
release it ships under, unnamed.

### Security

- **Release builds refuse to run under a debugger.** The release profile already pays a lot
  to make the shipped binary hard to read at rest — symbols stripped, fat LTO to dissolve the
  call structure, no debug info — and all of it is undone the moment someone attaches a live
  debugger to the running process: a breakpoint on the paint decrypt, a peek at the
  `cf_clearance` the session is holding, a step through the IPC guard. So the process now
  checks for an attached usermode debugger — `IsDebuggerPresent`/`CheckRemoteDebuggerPresent`
  on Windows, a non-zero `TracerPid` on Linux, the `P_TRACED` flag on macOS — at startup and
  on a slow poll after, and quietly exits if it finds one. The poll matters because attaching
  to a process that is already up is the usual way in, so a one-shot check at launch would
  miss the very thing it is meant to stop. Debug builds are exempt by construction — every
  check is compiled only into release, so `tauri dev` and the test suite stay debuggable.

## Unannounced — servers and paint sync

These ship in the app but are deliberately left out of the release notes: both need an
account on the control plane, which is invite-only, so announcing them would advertise
something almost nobody can use yet. They fold into the notes of whichever release opens
them up.

### Added
- **Create a server from the app.** The control plane launches an EC2 instance, installs
  the dedicated server and the agent on it, and the server appears in the Servers page. The
  app holds no cloud credentials — a desktop binary can be unpacked, and a key inside one
  would let anyone create infrastructure in our account — so the AWS key lives only as a
  Worker secret, scoped by IAM to instances tagged `mxb:managed` in a single region.
- **Cloud servers have a lifecycle.** Booting, ready with an address, a Join button, start and
  stop, a track picker, whether it's in the public list, and how many minutes until it shuts
  itself down. Previously the panel showed a raw instance id and a state string.
- **A booting server now reports its progress, and its failure.** Creating a server launches a
  machine that runs a long script with nobody watching: no console, no key pair, so
  `C:\mxb-bootstrap.log` cannot be read from outside — and the script's own failure trap shuts
  the instance down, which terminates it and destroys the log. A bootstrap that died at minute
  twelve and one still downloading a 2 GB installer were indistinguishable: a server that never
  turned up. The instance now posts each step to the control plane, and posts the tail of its
  transcript *before* shutting down, so a failure leaves an explanation behind.
- **"Create a server" says which step it is on** — `downloading the game`, `extracting the
  game`, `installing the agent` — instead of spinning for a quarter of an hour with nothing to
  show, and shows the reported error if the server gave up.
- **Publish a server you run to the public list, from the app.** Until now `servers` rows
  were hand-written SQL, so running a server and *having anyone able to join it* were
  separate problems — the second one solved by passing an address around privately. A
  server you manage in the app now has an "Add to the server list" button, and it appears
  in everyone's Join a server picker.
- **Nothing is typed to publish it.** The address is the agent's own host joined to the port
  it reports, and the name comes from the server's `.ini`. The only thing asked for is the
  region, which is the one fact no machine on this end can work out.
- **Your paints publish themselves.** Whenever you change your look, the app sends it up a
  second or so later — one publish for a burst of preset-flipping, not one per click. This
  closes the loop: publishing had a command but no button anywhere in the app, so nothing
  was ever uploaded and every roster was empty by construction.
- **Everyone else's paints arrive on their own**, pulled when you launch the game. Joining
  by address syncs that server; pressing Play syncs every server in the registry, since the
  game you're about to pick from the in-game browser never passes through us. Rosters are
  merged and de-duplicated first, so two servers sharing riders is one pass over the disk.
- **A paint-sync panel that says what's missing.** Publishing and syncing both happen in the
  background off actions you didn't ask for, and their only report was a line in the log — so
  "is this working?" had no answer anywhere on screen, and the most common failure looked
  exactly like success. The Servers page now shows, in a sentence each: whether your look is
  published and when it last went up, how many riders' paints you hold, and — when it isn't
  working — what that means and which button fixes it. It updates live as the background work
  runs.
- **A sync line in the sidebar**, alongside the FrostMod one, so the state is visible without
  going to look for it.
- **One-line pairing.** `mxb-agent` prints a code at startup carrying its own address and
  token; paste it into Add a server and both fields fill in. `public_url` in `agent.json`
  overrides the address for hosts behind NAT or a proxy.
- **`mxb://enroll?code=…` links**, so an invite can be clicked instead of transcribed. The
  link only prefills the field — enrolling is still a button you press, because a URL any
  website can open must not be able to spend an invite on its own.
- **`GET /tracks` on the agent**, so setting a track is a list of what that host actually
  has instead of a text box you spell a track name into from memory. Your own PC's library
  can't answer this — the operator's machine and the server box are different installs.
- **`POST /v1/servers` and `DELETE /v1/servers/:id`** on the control plane, with ownership:
  a server is recorded against the account that registered it, only that account can remove
  it, and the hand-seeded rows have no owner so the API can't touch them. Five servers per
  account, and one registration per address.
- **`GET /v1/servers/mine`**, which hands a server's agent token to the account that owns it —
  the only way to drive a box that has no console and prints its pairing code to nobody.
- **`POST /v1/servers/:id/bootstrap`**, authenticated by the agent token the box already holds,
  the same credential and the same refusal as `hello`. Stage names are validated and the stored
  log is capped and kept only on failure.
- **The agent ships as a build artifact**, served from R2 through the control plane. A
  booting instance holds no credentials and has no way to be given any, so that URL is
  unauthenticated by necessity; the bucket itself stays private.
- **A guided-tour step for the Servers page**, and a help hint on it. Every other screen had
  one.

### Changed
- **Nothing runs unattended.** Four separate things have to fail before a server can bill
  indefinitely: a cap of 2 concurrent instances counted *from EC2 rather than our own
  records*; destruction after 20 minutes with nobody connected; termination of any instance
  no database row points at; and a hard maximum lifetime that catches everything else — a
  hung bootstrap, an agent that never started, a failure nobody has thought of.
  Instances also launch with `InstanceInitiatedShutdownBehavior=terminate`, and the
  bootstrap's failure trap shuts the machine down, so a half-built server destroys itself
  rather than sitting idle on the bill.
- **A server is only advertised once we can reach it.** The control plane calls the agent's
  unauthenticated `/health` before publishing; an unreachable one is recorded and stays
  manageable, but is kept out of everyone's picker. A list full of servers nobody can
  connect to is worse than a short list. This can't prove the *game* port is open — that's
  UDP, and a Worker can't send one — so "reachable" means the host answers.
- **Addresses pointing into private space are refused outright**, before any request is
  made. The control plane fetches an operator-supplied URL, which makes it a
  request-forgery surface: `127.0.0.1`, RFC1918, carrier-grade NAT and the `169.254.169.254`
  metadata address are all rejected, as is any URL carrying credentials, a path or a query.
- **Join a server offers the servers we know about**, instead of an empty box wanting an IP
  address. The control plane has held a registry of them since the first migration and
  nothing ever showed it, so the answer to "where do I get the address" was nowhere in the
  app. Typing one is still there, for a server that isn't listed.
- **The server registry is public.** It was bearer-only, which meant the players most in
  need of a list — the ones who have never joined a server and have no address to type —
  were the only ones who couldn't see it. It returns the same name, region and address a
  server browser shows; `agent_url` is still withheld, so no admin API is advertised.
- **Adding a server shows one field, not four.** The pairing code carries the address and
  the token and the host supplies the name, so the manual fields sit behind a disclosure
  rather than implying they all need filling in — and the form now says where the code is
  printed.
- **Adding a server checks it before saving it**, and takes the server's name from the host
  rather than asking you to invent one. A wrong address or token now fails at the form
  instead of becoming a row that never loads.
- **The enroll panel says where an invite code comes from**, with a button through to the
  Discord. Invites are issued by hand and the field previously explained none of that.
- **Your rider name is picked from your MX Bikes profiles**, not typed. It had to match the
  game exactly and nothing checked that it did, which made a silent no-op the most likely
  outcome of enrolling. Typing is still there when no profiles are found.
- **Your GUID is claimed automatically** the first time one of your servers sees you
  connect — the app reads it from the server's log, where the game writes it next to your
  name. You can't read it off your own machine, so asking you to type it never made sense.
  The manual field is still there, one click away, for anyone not running a server.
- **Join a server is behind the Experimental switch**, with the rest of the multiplayer
  work. It rides on an undocumented connect flag, so it shouldn't sit under Play for
  everyone while that's still unconfirmed.
- **Publishing a whole profile costs one library scan, not one per bike.** Resolving a look
  walks `mods/bikes` recursively — every livery installed — and the publish path did that once
  per bike plus once per uploaded file. Loadouts are now planned in a batch against a single
  walk, and the upload takes its bytes from the files already hashed.
- **`GET /v1/fleet` no longer hands every enrolled account the address of every server.** The
  running count stays public to everyone, because that is what the concurrency cap is measured
  against; the instance list is scoped to its owner.
- **The on-screen description of paint sync matches what it does.** It promised automatic
  publishing on every look change before that was true.

### Fixed
- **Your look is published even if you never open the Locker.** Publishing only ever ran off
  a preset apply, so the commonest path there is — enroll, press Play — sent nothing at all,
  and the player appeared to everyone else in default gear with no indication anything was
  wrong. It now publishes when you enroll, when the app starts, when you press Play or Join,
  and whenever a preset is applied.
- **Changing your kit in the game's own garage publishes it.** MX Bikes writes the same
  `profile.ini` the app does; nothing was listening. A watcher on that file now catches it,
  filtered to `profile.ini` alone so the replay and telemetry churn a session produces can't
  set it off. Redundant fires cost nothing: the look is hashed and an unchanged one is never
  sent.
- **Switching Experimental on now starts watching for look changes straight away.** The
  watcher that notices you changing kit in the game's own garage was only ever started when
  the app launched, so turning the feature on left it stopped until the next restart — the
  app kept publishing when you applied a preset or pressed Play, but a change made in the
  garage went unnoticed for the rest of the session. That is the session you have just
  enrolled in, which makes it the worst one to be quietly missing. Switching it back off
  stops the watcher rather than leaving it running.
- **Every bike is published, not just the last one touched.** Storage held one loadout per
  account — `loadout_paints` had no bike dimension at all — so publishing a second bike
  deleted the first. A rider looked right on whichever bike the app last saw and default on
  every other. Both tables are rebuilt keyed by bike, and the app sends them together.
- **The sync no longer overwrites liveries you made yourself.** Any local paint whose name
  matched an incoming one was replaced, including your own artwork. It now records what it
  installs and will only ever replace that; anything else is yours and is kept, and reported.
  Two riders using one file name for different paints installs neither, rather than letting
  whichever roster answered first decide what everyone sees.
- **A server created from the app can now be reached.** Provisioning launched a machine and
  then lost it: the response carried no address and no token, nothing ever filled either in,
  and the row stayed unpublished forever — so the server could not be joined, managed or even
  deleted, only waited out by the idle reaper. The instance now announces itself once its
  agent answers, which fills in its address and puts it in the join picker.
- **A server whose name isn't plain Latin-1 can be created.** EC2 user data was encoded with
  `btoa`, which takes a "binary string" of one character per byte and throws on anything above
  U+00FF. Any server named with an emoji or a non-Latin script failed to launch with
  `InvalidCharacterError` and nothing else to go on. Found by trying to launch a real one.
- **A provisioned server can actually download the game.** The bootstrap fetched the installer
  with `Start-BitsTransfer`, which cannot work where it runs: EC2 user data executes as SYSTEM
  at boot with no interactive session, and BITS refuses with `0x800704DD` — "the user has not
  logged on to the network". Every launch died at that step. It now uses `curl.exe` from
  System32, which streams to disk without a session and retries on its own, and the size is
  checked afterwards so a truncated download fails loudly rather than extracting into nonsense.
  Found by launching a real one, and diagnosed in a single attempt because the instance now
  reports its transcript before shutting down.
- **A provisioned server's agent can read its own config.** `agent.json` was written by hand as
  JSON inside a PowerShell here-string, and the install path interpolated with single
  backslashes — so the file said `"game_dir": "C:\mxb\\game"`, and `\m` is not a valid JSON
  escape. The agent refused to parse it and exited immediately on every server ever
  provisioned. It is now built with `ConvertTo-Json`, which escapes properly, and the file is
  parsed once on the box before the agent is asked to.
- **The idle reaper could never have reaped anything.** It read the agent address from a
  column that provisioning cannot fill in — EC2 assigns the public IP while the instance
  boots, long after the row is written — so every provisioned server looked permanently
  unreachable and was skipped forever. It now takes the address from EC2's own view.
- **Paint sync no longer syncs one hard-coded server.** The Servers page asked for
  `eu-frankfurt-1` by name regardless of where you were riding; it now resolves the server
  you actually joined, matching a registered one by address or falling back to the address
  itself.
- **The agent's track list no longer offers things that aren't tracks.** A folder tracks are
  filed into (`EU`) and the interior of an extracted one (`data`) both came back as
  selectable names, and picking either would have restarted the server into nothing. It now
  uses the same marker files the app's own library scanner keys on, and stops descending
  once it has found a track.

## 2026-08-10 — v0.9.1 — The Designer paints, Play works on a Mac, and SteamOS stops opening to a white screen

On top of v0.9.0 — everything that release added is still the news, and its notes are
repeated below.

Worth knowing: the Mac launch has been tested against a stand-in for Wine, not
against a real bottle, so if Play does something odd on your machine the app log names the
exact command it ran — please send it.

Also worth knowing: the Designer's new UV map has been checked against synthetic meshes, not
against a real bike's geometry — and fitting and clipping a layer to a part both read from it,
so all three are right or wrong together. Hover the sheet with the map on: if the part it names
isn't the panel you're over, that's the thing to report, and it explains the rest.

### Added
- **You can paint on a template.** The Designer could stack images and text on the sheets of an
  unpacked paint, but it could not put down a single pixel — a fade across a shroud or a stripe
  cut to follow a panel seam meant leaving for an image editor, exporting, coming back, and
  losing the live-on-the-model loop that is the point of the tab. It has a tool kit now: a soft
  brush with size, edge and strength, an eraser, a gradient, a fill, and rectangle, ellipse and
  line. They land on the 2D sheet and on the 3D model at the same time, while you drag.
- **A gradient that carries one colour into another.** Drag across the sheet to say where the
  transition happens — the drag is the axis, not the extent, so everything before it is the
  first colour and everything past it is the second. Linear or radial, and it can end at
  nothing instead of at a colour, which is the version a livery usually wants.
- **Painting happens on its own layer.** A "Paint layer" sits in the stack like any other, so it
  gets opacity, blend mode, visibility and stacking for free — and the template underneath is
  never written to, so hiding the layer gets the untouched template back. Picking up a brush
  with nothing to paint into makes one rather than doing nothing.
- **Undo, for strokes.** ⌘Z and ⇧⌘Z step through painting, remembering as much as fits in a
  fixed memory budget — six steps on a 2048² sheet, a couple of dozen on a small one. Layer
  edits are not part of it.
- **Tools have keys.** V, B, E, G, F, R, O and L. Hold Shift for straight lines, squares and
  circles; right-drag still pans, which matters more with a brush than with a logo.
- **The Designer can show you what you're drawing on.** A livery is drawn flat and worn curved,
  and the flat version gives away almost nothing about which rectangle of it ends up on a
  shroud — so a sheet has a **reference underlay** now, and it answers that two ways. **Template**
  lifts the paint you started from *out* of the sheet and shows it faintly underneath to trace
  over; it stops being part of what you save, which is the difference between drawing *from* a
  paint and drawing *over* one. **UV map** reads the model already standing beside the canvas
  and draws its bodywork where it actually lands on the sheet, each piece in its own colour —
  the thing an image editor cannot tell you. Neither is ever composited, staged or saved: they
  live outside the sheet entirely, so a guide cannot end up shipped inside somebody's livery.
  Both sit **underneath** what you're drawing — a ghost, not an overlay — so they show through
  wherever the sheet is still transparent, which is exactly where you need to know which piece
  of bodywork you're about to paint on. The two are meant to be used together: lifting the
  template out is what leaves the sheet transparent enough to see the islands through it, and
  the panel says so when a still-opaque template is burying the reference.
- **Layers resize by their corners.** The selected layer's box has grabbable handles, dragged
  from the centre the same way the inspector's slider scales from it, so the two controls agree
  about where a logo grows from. The slider stays for typing an exact number; the corners are
  for the other 90% of the time. Handles are still drawn on a layer too small to grab one —
  the box is how you see what's selected — but the grab itself steps aside there rather than
  leaving a tiny layer resizable and no longer draggable.
- **A sheet name the model never asks for now says so.** Turning on the UV map for a sheet
  nothing on the mesh binds reports it in the panel instead of drawing an empty overlay, which
  had been indistinguishable from one still loading. It's the same mistake that makes a paint
  load and show nothing, caught before the save rather than after it.
- **Drop a photo onto a specific piece of bodywork.** The UV map could show you where the shroud
  was; it couldn't help you put anything there. Now the model's parts are a list you can pick
  from, and a layer pinned to one gets two things: **Fit to part** places and scales it to cover
  that panel, and the layer is **clipped** to the panel's outline, so a photo grabbed off the
  internet stops at the seam instead of bleeding across the fender next to it. Fit *covers*
  rather than fits inside — a livery panel with the sheet showing through at two edges isn't
  what anyone meant — and the clip is what trims the overspill. It works on a paint layer too,
  which is how you brush freely and still stay inside the shroud. Parts split across several
  mesh nodes under the same name are listed once, biggest first: a bike's shroud is regularly
  three nodes that all call themselves `shroud`, and three entries holding a third of the
  answer each would be a worse menu than none.
- **The sheet says which part you're pointing at.** Hovering names the piece of bodywork under
  the cursor, and outlines it while the UV map is on. The islands say a panel is *there*; only
  the name says which one it is — and it's the fastest way to check the map is landing where the
  bodywork actually is.
- **Play and Join Server work on macOS.** MX Bikes is a Windows game, so on a Mac it runs
  inside a CrossOver, Whisky or Wine bottle — and the app, which had a launcher for Windows
  and one for Linux, simply refused: *"Launching MX Bikes is supported on Windows and Linux
  only."* It launches now, through whichever wrapper owns the bottle the game sits in. That
  bottle is worked out from the install folder itself: every wrapper keeps its fake `C:` drive
  at `drive_c`, so whatever is above it is the prefix, and no wrapper's private layout has to
  be guessed at. CrossOver bottles are started by name, the way CodeWeavers documents, so the
  bottle's own graphics settings apply instead of being skipped; everything else is pointed
  straight at the prefix. Joining a server goes the same way, connect flag and all.
- **The app finds a bottled install by itself.** Setup and Settings only ever looked where a
  *native* Mac game would be — Steam under `~/Library`, mods under `~/Documents` — neither of
  which a Windows game inside a bottle ever touches. A Mac player had to type a path like
  `…/Bottles/MXB/drive_c/…` by hand before anything worked at all. Both detectors now search
  the CrossOver and Whisky bottles on the machine, including a Windows Steam installed inside
  one, and the setup screen's folder hint points at the bottle rather than at `Documents`.
- **The sidebar knows when the game is up on a Mac.** Under Wine the game is an ordinary
  process, so Play now shows "MX Bikes running" instead of quietly starting a second copy.
- **A Wine runner picker in Settings**, for when the automatic choice is wrong or the wrapper
  lives somewhere unusual. It also shows which runner was found and how many bottles the app
  can see — so a bottle it *can't* see shows up as missing before you press Play, not after.
- **"What's new" credits the people who paid for it.** The update notice now names the
  supporters underneath the release it's announcing, and opens the full thank-you list in
  Settings when you click it. The names are read live rather than baked into the build, so
  somebody who started supporting after this version was cut is still thanked by it — and the
  credit is part of the modal itself, not of any one release's entry, so every future update
  carries it without having to remember to. It credits and links; the button that asks for
  anything stays on the Settings page, because an update notice is the wrong place to hold
  out a hat.

### Changed
- **A roster means one grid, not the whole platform.** `GET /v1/roster` took a server and
  ignored it, because nothing recorded where anyone was, so every rider downloaded the paints
  of every other enrolled rider. Each app now reports the server it launched into, and a roster
  returns the riders actually on it. A rider whose app goes quiet for ten minutes drops out.

### Fixed
- **The Mac build starts at all.** It aborted on launch before drawing anything — which would
  have made the Mac work above impossible to reach in the very release that added it. The
  drag-drop fix earlier in this cycle moved the main window out of Tauri's startup and into
  the app's own, so the handler can be switched off under Wine; that needs `"create": false`
  in the window config, and it was set in the base config only. macOS keeps its own overrides
  — the rounded title bar — and that file *replaces* the window config rather than merging
  into it, so the flag was dropped on macOS alone: Tauri opened the window itself, the app
  opened a second one under the same name, and the process aborted on the duplicate. Windows
  never had an override, and Linux's doesn't name the window, which is why only the Mac was
  hit and no beta caught it.
- **The Linux app opens to its interface on SteamOS instead of a white screen.** Our AppImage
  carries Ubuntu 22.04's libwayland next to whatever Mesa the host ships — the pairing the
  AppImage excludelist warns about — and WebKitGTK 2.46 and later abort outright when that
  leaves them unable to create an EGL display (`EGL_BAD_PARAMETER`). The window came up and
  nothing ever painted. AppImage runs on a Wayland session now start through XWayland, which
  never goes down that path; both SteamOS modes qualify, Desktop and Game. Installed
  `.deb`/`.rpm` builds link the host's own libraries, so they're left on native Wayland, and
  an explicit `GDK_BACKEND=wayland` still wins anywhere.
- **`MXB_SAFE_GRAPHICS=1`, for a white screen that survives all that** — one variable that also
  turns off GPU compositing and renders in software. The startup log now records the session
  the app began under and every graphics knob it settled on, so the next report of a blank
  window arrives with something to read.
- **A rider who joins after you now shows up properly.** The pull happened once, at launch, so
  paint sync was lopsided: whoever joined last saw everyone, and whoever was there first never
  saw anyone who arrived afterwards — they had pulled before those riders existed. The app now
  keeps checking for the length of the session and installs what turns up.

## 2026-08-10 — v0.9.0 — A studio for paints, the Shop installing what you bought, and presets that carry their own mods

### Added
- **Share a preset as a complete bundle, not just a code.** A share code carries the *names*
  of what a look is made of, which is no use to someone who owns none of it — they get your
  preset and a list of things to go and find. **Create full bundle** in the Share dialog
  gathers every asset the loadout actually references — bike livery, helmet and its paint,
  goggles, suit, gloves, boots, protection, tyres, even a model-swap variant — zips them into
  a `mods/`-shaped tree with the preset beside them, and puts the download inside the code.
  **Full import** at the other end unpacks the lot into the folders the game reads, so a rider
  with an empty mods folder ends up wearing exactly what you built, first try. Folders are
  resolved as they're gathered, so a bundle carries real files rather than links pointing at
  your disk. A bundle over 200 MB is refused up front, with its size named, instead of after
  the upload.
- **A paint designer, and one Studio instead of three tabs.** Designing a livery meant leaving
  for a web editor, exporting a `.tga`, packing it, launching, looking, and starting over —
  the loop was long enough that most of it happened blind. The **Designer** closes it: start
  from a paint already installed for the model (which is how the sheets arrive named the way
  the mesh binds them), stack images and text on top, drag them around, and **the bike or
  rider beside you wears the drawing as you draw it**. Save writes the packed `.pnt` the game
  reads, through the same destination picker, overwrite prompt and folder rules Paints already
  used. No brushes and no filters — pixels still come from wherever you like drawing them;
  this places them and knows where they go.
- **Designer, Paints and Rider now live under one Studio tab**, switched by a segmented
  control. They were three sidebar entries answering three halves of one question, and the
  sidebar had started listing features rather than places; it's back to seven entries.
- **The Studio works under GP Bikes too.** Building a `.pnt` is the same job for either title —
  same container, same encoder, same folders — and only the 3D preview needs part bindings GP
  Bikes doesn't have yet. So Designer and Paints are both there, the preview says plainly why
  it isn't, and the Rider tab (which *is* the rig) stays MX Bikes-only. Paint destinations are
  read from the game's own rider layout rather than listed in the app, so GP Bikes is offered
  its three — bike livery, helmet, rider kit — instead of MX Bikes' boots and protection
  folders it has no use for.
- **The sidebar collapses to icons**, and the Designer's sheets/layers rail folds away, for
  when the canvas and the model are what you want the width for.
- **A new Paints tab turns image files into paints the game loads.** MX Bikes reads a paint
  as a packed container of compressed texture sheets, which no image editor writes — so
  until now a livery drawn in GIMP or Photoshop had to go through somebody else's converter
  before the game, or this app's 3D preview, would look at it. Pick the sheets (`.tga`,
  `.png`, `.jpg`, `.bmp`, `.webp`), say what they're for, and the app builds the `.pnt` and
  installs it where the game expects it: `mods/bikes/<Bike>/paints`,
  `rider/helmets/<Helmet>/paints` or `goggles`, boots, protection, and a rider profile's
  kit or gloves. Or save it to a folder of your own, to share.
- **Unpack an existing paint into editable `.tga` sheets.** This is how you get a template
  that actually fits the model: the sheets come out named the way the mesh binds them
  (`livery`, `rider`, `shell`…), open in any editor, and go straight back in under the same
  names. Extracted to `Documents\MXB App\Paint Templates\<paint>` and loaded into the studio
  in one step, so the round trip is edit → **Reload from disk** → **Save paint**.
- **Names are the part that decides whether a paint works, so the studio shows them.** A
  `.pnt` supplies textures *by name* and the mesh binds whichever names it asked for — a
  sheet called `livery` lands on the bodywork, the same sheet called `my_livery` lands
  nowhere. The studio reads the names the paints already installed for that model use (from
  their headers — no pixels decoded), lists them, and flags a sheet whose name isn't one of
  them before you save.
- **Preview what you just saved on the real model**, through the viewer the app already
  has: a bike livery on its bike, a helmet or goggle paint on that helmet, a kit on the
  rider.
- **Sheets that aren't a power of two are resized to one, and say so.** MX Bikes is a
  DirectX 9 title and its textures are powers of two throughout; a 1000×1000 export — which
  GIMP will happily make — would otherwise be packed into a file the game refuses, and the
  failure would land in-game rather than in the app.
- **Pick a ReShade preset from Settings.** A new ReShade card lists every preset you have —
  the ones the app installed and any already sitting loose in your game folder — and switching
  between them is one click. There's an "Off" entry that runs no effects, so you can compare a
  preset against the stock look without uninstalling anything.
- **Browse and install ReShade presets like any other mod.** mxb-mods' ReShade Presets
  category is now a tab in Browse. Installing one files the preset where the app can find it,
  and puts any effects and lookup textures the download bundles where ReShade looks for them —
  the usual reason a preset "does nothing" after a manual install.
- **Drop a preset on the app.** A `.ini` or an archive of them is recognised as a ReShade
  preset and goes straight to the right place.
- **The app says when ReShade is installed for the wrong graphics API.** MX Bikes and GP Bikes
  render with OpenGL, and ReShade's installer offers DirectX first — a DirectX install is
  never loaded by the game and looks like ReShade simply not working. The card names that
  specifically, and points at the fix.
- **Presets warn when they need effects you don't have.** A preset that switches on a shader
  that isn't installed renders without it and looks like it did nothing; the card lists what's
  missing instead.

  Getting ReShade itself is still a trip to reshade.me — it asks that its binaries not be
  redistributed, so the app detects it and links out rather than bundling or downloading it.
- **Install what you bought on the MX Bikes Shop, from inside the app.** The Shop tab now has
  two halves — **Catalog**, the store's public listing as before, and **My purchases**, which
  signs in to your own mxbikes-shop.com account and shows everything you've already paid for.
  Cards carry the store's own artwork and author, a product that ships several files (PRO/AMS
  and the like) is one card with a picker rather than several, and anything already in your
  library is badged as installed.
- **Purchases install through the same review sheet a drag-and-drop uses.** The file is
  downloaded with a progress bar, then read to see what it actually contains, and the sheet
  says where each piece will land and warns about collisions before anything is written.
- **An Import button in the Library, for setups drag-and-drop never reaches.** Dropping a
  download on the window stays the fast path, but the OS drop event doesn't arrive
  everywhere — remote desktops and some shells eat it — and where it doesn't, there was no
  other way to install a file you'd already downloaded. **Import → Choose files…** (or
  **Choose a folder…**, for an unpacked track) stages exactly what a drop stages: same
  classification, same review sheet showing where each piece lands, same collision
  warnings, and nothing written until you confirm.
- **Presets can use a custom riding style.** The **Riding style** slot only ever offered the
  two styles the game ships, so a style you had installed could not be picked — you could
  type its name in by hand, but the preset then flagged it as a mod you were missing, never
  packed it into a share code, and Manage was free to park it right before a race. The slot
  now lists what is installed in `mods/rider/animations` alongside the stock `mx` and `sm`,
  a shared preset carries the style with it like it already carries helmets and paints, and
  Manage keeps it. **MX Bikes and GP Bikes both**, which is the point: the two games load
  riding styles from the same folder and record the pick in the same `[riding_style]` line.
- **MX Bikes lists riding styles in the Library**, in the Rider tab under their own heading,
  and offers `mods/rider/animations` when you install one. GP Bikes already did both; MX
  Bikes was treated as if it had no such folder, so a riding style installed there was
  invisible to the app.
- **FrostMod can be stopped from the app.** The sidebar pill and the FrostMod section in
  Settings now offer a stop control while it's running, next to the reload and start ones —
  until now the only way out was Task Manager or quitting the app from the tray. It stops
  FrostMod whoever started it: a `frostmod.exe` left behind by an earlier session, or one
  launched by hand, is no longer out of reach just because this app didn't spawn it. The app
  waits for the process to actually go before saying it stopped, so a FrostMod that survives
  the attempt (running elevated, or as another user) is reported rather than papered over with
  a success message the status pill contradicts a second later. Stopping is a one-off — it
  doesn't touch the "Run FrostMod automatically" setting, so the next app launch behaves as
  configured.
- **"msvcr90.dll was not found" is now something the app explains and fixes.** MX Bikes is
  a Visual C++ 2008 build, and it asks Windows for that runtime by manifest rather than by
  path — which resolves either machine-wide or out of a private copy sitting in the game
  folder. On a PC living on the second one the game launches perfectly while nothing loaded
  from anywhere else can find the runtime, and FrostMod is loaded from somewhere else. The
  result was the worst kind of bug report: the game works, FrostMod doesn't, and Windows
  puts a bare error box over the screen that names a DLL and nothing else. The app now
  checks for that runtime, and for the newer one `frostmod.dll` itself needs, says which is
  missing in plain language, and installs it from Microsoft with one button.
- **The warning goes where it'll be seen.** A bar at the top of the app, not just a line in
  Settings — nothing about the symptom suggests Settings is where to look.
- **A beta now announces itself in the beta Discord channel.** Until now a suffixed tag
  built and published quietly and testers only heard about it if someone told them, because
  the announcement job skipped pre-releases outright. It runs for them now, and the tag
  decides which channel it reaches: a beta posts to the beta webhook, a full release to the
  release one, so testers hear immediately while everyone else still hears about a version
  once — when the updater can actually hand it to them.
  - The beta message says what it is before it says what's in it — a beta build of the
    version it names, which the updater won't offer you, so install it from the links in the
    message. Same fact the release page leads with. It's titled and coloured as a beta, and
    reads the changelog section for the version it's a build of, so it carries that
    release's headline once it's written and simply omits it before then.
  - The beta webhook is its own `DISCORD_BETA_WEBHOOK_URL` secret and the script never falls
    back from one webhook to the other: a beta landing in the channel every player watches
    is worse than a beta nobody announced.

- **Purchases works like the rest of the app now.** The tab you install your bought mods from
  was a bare grid: no way to see what something actually was before installing it, no way to
  find one among sixty, and an "Installed" badge that mostly didn't light up. It now has the
  catalog's search, category pills, sorting (recently purchased, name, or not-installed-first)
  and a full detail page — screenshots, description, author — reached by clicking a purchase's
  artwork, the same as the catalog.
- **Installing a purchase now works exactly like installing from Browse.** Add to Library asks
  where it should go — the same destination picker, with the folders you already use and the
  one you picked last time — confirms first if you already have it, then queues the install and
  reports it on the same card, with the same FrostMod reload. Starting a second install while
  one is running queues it instead of freezing the grid, which is what the purchases tab used
  to do.
- **The "Installed" badge is now a fact rather than a guess.** It used to compare the store's
  product name against your folder names, and those routinely disagree — *2022 ARL MX Round 1*
  ships as `2022.ARL.MX.RD01.pkz` and lands in a folder named after the file, so the badge
  missed. Each install now records what it put where. Anything installed before this keeps the
  old fuzzy match as a fallback.

### Changed
- **Share and Expand look like the buttons they are.** Sharing a preset was one of four
  identical grey glyphs on the card, and the 3D preview's expand control was a tooltip away
  from invisible. Both now keep a background at rest.
- The 3D viewer can be handed textures the backend has never seen, which is what lets the
  Designer's canvas appear on real geometry. Everything else still arrives by token, unchanged.
- Switching between the Studio's tabs no longer throws away what you were doing in the one you
  left.
- Sheets unpacked in Paints can be sent straight to the Designer to draw on, rather than
  unpacked a second time.
- **FrostMod still starts when a runtime is missing.** It's a warning, not a gate: we can't
  tell from outside which PCs manage to inject anyway, and refusing to launch would take
  FrostMod away from anyone the check is wrong about.
- **Opening a paint in the viewer is fast.** A gear paint is tens of megabytes of compressed
  pixels — three 4096² sheets — and every one of them was inflated one after another, then
  copied whole before being downscaled. They now inflate in parallel off a header walk that
  reads the image table without touching a pixel, and the copy is gone. The roughness sheet
  isn't decoded at all: the viewer samples a diffuse and a normal map, so that plane was 67 MB
  allocated, resized, sent to the webview and turned into a mipmapped texture nothing binds.
  Paints are also kept once decoded, so re-opening one or flicking back to it in the picker
  costs nothing.
- **Developer builds no longer run the paint decoder unoptimized.** `cargo`'s default leaves
  every crate at `opt-level = 0` in a debug build, and essentially all of this work happens
  inside `flate2` and `image`. Dependencies now build optimized and our own crate lightly so,
  which is what made a locally-run app take seconds where the shipped one took a fraction of
  one. Release builds are untouched.

### Fixed
- **A dialog keeps its contents inside its own window.** A dialog lays itself out as a grid,
  and a grid column grows to fit whatever inside it refuses to wrap — so a footer carrying a
  third button, or a mod name with no spaces in it, quietly pushed the text box out past the
  dialog's edge. Fixed for every dialog at once rather than the one it was noticed in: a
  crowded footer wraps, and long names break instead of shoving.
- **Dropping paints no longer leaves the review sheet spinning.** Working out what a dropped
  `.pnt` is comes down to one question — which model does it paint? — and the file answers it
  in its texture names: an outfit carries `rider`, a bike livery carries `framecompletemap`.
  Reading those names decompressed every sheet in the file first, which for one 38 MB outfit is
  a fifth of a second and 200 MB of pixels, all of it thrown away unlooked-at. A pack with one
  folder per paint paid that bill for every paint in it, one after another, and never got to
  the end. The names sit in the file's headers, each of which states how far the next one is,
  so they are now read by seeking past the pixels rather than through them: 0.6 ms instead of
  204 ms for that same outfit, and nothing decompressed at all. A sealed paint still has to be
  decrypted whole before it has headers to read, and comes out about five times faster.
- **A drop no longer rescans your mods folder once per row.** The list of bikes a paint could
  go on, and of folders a track could be filed in, was rebuilt for every row in the sheet —
  reopening every installed bike's `.pkz` each time — for lists that cannot change while you
  are looking at them. The folder is now read once per drop and every row shares it.
- **A corrupt `.pnt` is refused instead of being believed.** How many textures a paint holds
  and how big each one is are numbers read out of the file before anything has checked them,
  and both were handed straight to an allocation. A damaged or truncated paint could ask for
  more memory than the machine has, or expand without limit while decompressing. Both are now
  bounded well above anything a real paint carries, so a bad file is an error on that file
  rather than something that takes the app down with it.
- **Protection paints were being saved to a folder the game doesn't read.** Paint Studio wrote
  them to `rider/protection/<model>/paints` — the singular folder an old version of this app
  used, marked un-installable ever since — while the model itself lives in `rider/protections/`
  and every other path in the app installs there. The paint saved, the app said so, and the
  gear turned up unpainted in game. Destinations are now derived from the folders the game
  actually loads, so the two can't drift apart again.
- The Designer's "Start from a paint…" gave no sign it was working while it unpacked, and said
  nothing at all if the paint yielded no sheets.
- **Signing in to the Shop no longer signs you straight back out.** A sign-in would land, show
  the Purchases tab for a second, and drop to the signed-out screen again — every time, for
  anyone whose stored session had gone stale. Your purchases are read out of a hidden browser
  window that stays parked on the store, and nothing was closing that window when the session
  underneath it changed: it kept the page it already had, which — after a failed read, or a
  sign-out — was the store's own login form. So the very first thing a successful sign-in did
  was re-read that form and conclude the session had expired. Signing in now drops the window
  along with the old cookies, and re-loads the purchases page rather than trusting whatever was
  on screen. The same window is also dropped whenever the store answers that you are signed
  out, so one failed read can no longer make every attempt after it fail the same way.
- **The Purchases tab no longer claims you are signed in when you aren't.** The app remembered
  a sign-in in a file that could outlive the browser's cookies, so opening the tab rendered as
  signed in, failed its first read, and flipped to signed out — the same flicker, with no
  sign-in involved. The store telling us you are signed out now clears that record. Your
  Cloudflare pass is deliberately kept, so signing back in doesn't have to sit through a fresh
  challenge; **Log out** still clears everything, as it always did.
- **The MX Bikes Shop sign-in no longer loops on "Verify you are human", and your purchases
  install again.** The store now puts a Cloudflare *managed* challenge in front of every page
  the signed-in half touches — the login form, the purchases list, and the file downloads
  themselves. Only a real browser can clear one of those, by running its JavaScript, and the
  pass it earns can't be handed to an HTTP client, so the app was asking for pages it could
  never be given. Two things came of that: signing in sent you to the purchases page the
  moment your password was accepted, straight into a second challenge, which is the loop; and
  even a sign-in that got through had nothing behind it, because listing and downloading were
  refused the same way.

  The whole signed-in flow now happens inside a real browser window instead. Signing in lands
  on a page Cloudflare doesn't gate, your purchases are read from a hidden window that has
  actually cleared the check, and a bought file is downloaded by the browser itself straight
  into the staging folder — so nothing large is squeezed through JavaScript. Browsing the
  public catalog was never affected and is unchanged.

  Two side effects worth knowing: an install now shows megabytes downloaded rather than a
  percentage, because the browser reports a start and a finish and nothing in between; and
  **Log out** now clears the browser's cookies too, which it has to, so the next sign-in is a
  real one.
- **A sign-in that fails now says so.** After five minutes of getting nowhere the app gave up
  in complete silence — no message, no log line — which is what made a stuck challenge look
  like an app that had simply hung. It now reports the failure and closes the dead window, and
  writes which cookies the window ended up with (names only, never values) so a log says
  whether the challenge ever cleared.
- **Helmets, boots and protection now install into a folder of their own.** A gear mod
  packaged as a `.pkz` — which is how locked mods are distributed — unpacks to a single
  folder, and the app was unwrapping it and dropping the contents straight into
  `mods/rider/helmets`. The game only loads a model as `helmets/<Model>/…`, so the helmet
  became unloadable and invisible: it never appeared in the Rider tab's picker, and the
  `paints` and `goggles` folders it arrived with were listed there in its place.
- **The Rider tab offers to gather a gear mod that was installed loose.** Anything already
  scattered by the above stays broken until it's moved, so the tab now spots it, names the
  folder it will make (taken from the mod's own descriptor) and lists exactly what will
  move before you press Repair. Packaged `.pkz` models and models already filed correctly
  are left alone.
- **"A helmets mod was installed loose" no longer fires on a paint pack.** The repair asked
  to gather anything it found sitting in `mods/rider/helmets` — including a bare
  `paints/`/`goggles/` pair, which is not a scattered helmet at all but liveries for one that
  is already installed. Paints for a packaged helmet have nowhere else to live, since nothing
  can be written inside a `.pkz`. Repairing them built a helmet out of the liveries: a folder
  with no mesh, offered by every picker as a model, with the real helmet's paints filed under
  a name the loader never looks for. The repair now only offers itself when a model is
  genuinely there — a mesh in the gear areas, a descriptor for riding-style animations, which
  ship no mesh and no paints either.
- **Two mods scattered into one folder are left alone instead of fused.** Nothing on disk
  says which mesh, config or livery came from which mod, so gathering them under one name
  produced a model that never existed. Two descriptors in an area root is now a refusal, with
  the reason in the log.
- **A repair that fails part-way puts everything back.** It stopped at the first file that
  wouldn't move — a file the running game holds open, on Windows — leaving the mesh gathered
  and `paints/`/`goggles/` still in the area root, which shows the model *and* both strays in
  the picker and reads as the repair having split the helmet up. It is now all-or-nothing.
- **A packed gear item and a folder of the same name are now one item, not two.** A `.pkz`
  helmet with paints installed loose beside it (which is where the game looks, and where the
  studio writes) only ever showed one side of itself: whichever the loader resolved first.
  A folder holding nothing but paints hid the archive entirely — the picker listed the new
  paint alone and the preview lost the mesh it belonged to. Both are read now, the folder
  winning a name clash because it's what was installed last.
- **An empty paint slot shows the model's own look, not a paint you never chose.** The stock
  helmet came out bronze on the Rider tab while the Library showed that same helmet white
  under "Stock", and picking a helmet mod without naming a paint quietly dressed it in
  whichever paint that mod happened to list first. Leaving a paint slot empty is how a
  loadout says "the model's own look" — but the loader read it as a name it couldn't find,
  and that case deliberately falls back to the first paint in the folder so a renamed livery
  still shows up textured rather than bare grey. The game's own helmet folder happens to list
  `black_yellow` first, and that is the bronze. An empty slot now reaches the texture baked
  into the mesh, which is exactly what the Library means by "Stock" — both ask the model the
  same question now, so the two views can't disagree about it again. A paint that *is* named
  but missing still falls back as it always did, and a mod that ships paints without baking a
  shell texture into its mesh keeps that fallback too, rather than turning up bare.
- **A purchased bike or gear set no longer installs as if it were a track.** The old path
  picked a destination by looking for keywords in the *product name* and otherwise assumed
  tracks, so bikes, paints and gear were filed into a tracks-derived folder silently, with no
  preview and no collision check. Destination now comes from the archive's contents.
- **Retrying a failed install no longer breaks the install.** Downloads are meant to run one
  at a time, but the Retry button on a failure went straight to the installer instead of the
  queue — so a second, impatient click started a *parallel* run of the same mod. Both runs
  used a staging folder named after the mod, and the newcomer wiped it clean on the way in,
  deleting the files the first run was still copying. The failure landed as a bare
  "os error 2", most often on a livery, and clicking Retry again only made it likelier. Retry
  now joins the queue, a mod already installing to the same place ignores a repeat click, and
  every install stages into a folder of its own.
- **A failed install says which file it failed on.** The error reached you as a raw system
  code with no path in it — nothing to act on and nothing to report. It now names the file
  and where it was going, and the failure is written to the log rather than living only in a
  toast you have to catch before it goes.
- **One unreadable file no longer sinks a whole install.** A shortcut whose target has gone
  away, or a file an antivirus pulls out mid-install, used to fail everything that came with
  it. Those entries are skipped and noted in the log; the rest of the mod installs.
- **Installing over a running copy no longer stops at "error opening file for writing".**
  The file it named, `frost.exe`, is the app's own program file, and Windows won't let
  anything overwrite a program image that is still held — which the app's often is, since it
  hides in the tray, starts at login, and launches the installer from inside itself when you
  update in-app. Closing it first isn't enough on its own: the hold can outlive the process,
  by a copy still tearing down or an antivirus reading the image as it exits, which is why
  the installer's own "MXB App is running" prompt never appeared before the failure. The
  installer now clears the name by whatever means Windows allows — delete it, retry for a
  couple of seconds while a dying copy lets go, and failing that rename it aside, which
  Windows permits even for a file in use — then sweeps up what it moved once the new build
  is in place. The uninstaller does the same, since it's the installed build's uninstaller
  that the next version runs, and a failed one is what used to bounce you back to the
  "already installed" page for good.
- **An in-app update can no longer kill its own installer.** Closing the app took the whole
  process tree with it, and the installer the app had just launched was part of that tree.
  It now closes the app alone; the browser processes that the tree kill was there for exit
  with it anyway.
- **Opening MXB App while it's already running shows the window you had, instead of starting
  a second copy.** Closing the window parks the app in the tray rather than quitting it —
  that part is deliberate, it's what keeps FrostMod connected — but nothing stopped the next
  launch from building a whole new app beside it. Open it five times over a day and you ended
  up with five of everything: five windows, five tray icons to go and quit one by one under
  the overflow arrow, five FrostMods. A launch now hands off to the copy already running and
  brings its window forward, the same as clicking the tray icon. Launch-at-login is covered
  too — the instance that started with Windows is the one your first launch of the day
  reveals, rather than the one it stacks on top of.
- **A mods folder you moved with `mxbikes.ini` now works.** Plenty of players keep their
  content somewhere short like `C:\mods` — junctioning one rider paint into six model
  folders needs paths that OneDrive and a deep `Documents` tree can't give you. The app
  couldn't be pointed at such a folder: picking it silently rewrote your setting to the
  drive root, and auto-detection went to `Documents\PiBoSo\MX Bikes` instead, found no
  `mods` inside it, and came up missing gear, paints and bikes with nothing to explain why.
  The folder you pick is now the folder used, whether it's the game folder or the mods
  folder itself.
- **The app reads `mxbikes.ini` to find a relocated mods folder on its own.** The game
  already knows where your content is; setup now asks it instead of guessing. Profiles,
  which don't move with the mods folder, are pinned to where they actually stayed.
- **FrostMod was being handed the wrong folder.** It appends `\tracks` and `\bikes` to what
  the app gives it, and the app was sending the folder one level above — so its track
  manager and model swap were pointed at folders that don't exist. Affected everyone, not
  just relocated setups; it just never announced itself.
- **Settings says which folder mods are actually read from** when that isn't the obvious
  `<picked>\mods`, and warns when the folder isn't there at all.
- **Settings offers Stop for a FrostMod it didn't install.** The button was hidden unless
  the app had put FrostMod there itself — so the one case that most needs a stop, a
  `frostmod.exe` running that the app didn't start, had no button. The backend could
  always kill it; only the button was missing. (The sidebar's stop control was unaffected.)
- **Browse keeps your place when you look at a mod and come back.** Opening a mod used to
  throw away the search you typed, the category you picked, the sort order, every page you'd
  loaded with "Load more" and how far you'd scrolled — Back dropped you at the top of a fresh,
  unfiltered listing, which made working through a long category one mod at a time miserable.
  The grid now sits exactly where you left it, down to the row of cards, and nothing is
  re-fetched on the way back. It survives a trip to Library or Settings too, and the in-game
  overlay behaves the same way.
- **The Linux app opens to its interface instead of a white screen.** On SteamOS the window
  appeared, the title bar drew, and the inside stayed blank with nothing in the terminal to
  explain it. The AppImage carries its own copy of the web engine, and that engine tries to
  hand frames to the graphics driver through a fast path the host's driver answers
  differently than the one it was built against — so it drew nothing at all, silently. It now
  takes the ordinary path by default, which paints on every machine and costs nothing anyone
  will notice on a UI this static. A machine that handles the fast path can still ask for it
  back with `WEBKIT_DISABLE_DMABUF_RENDERER=0`. The startup log now records which path a run
  took, so the next report of a blank window can be read straight from the log.

## 2026-08-09 — v0.8.1 — GP Bikes' mod pictures

A patch on top of v0.8.0 — everything that release added is still the news, and its notes are
repeated below.

### Fixed
- **GP Bikes mods show their pictures in Browse.** Every card in the GP grid came up blank,
  and so did the pictures inside a mod's page. The app fetches thumbnails through its own
  cache rather than letting the page load them directly, and that cache only ever knew
  mxb-mods.com and the store — gpb-mods.com wasn't on the list, so every GP image was refused
  before it was ever requested. The list is now built from the games the app drives, so a
  title's catalog can't be added without its pictures working.
- **GP thumbnails are fetched as GP Bikes' own visitor.** They were going out through the
  store's session, which holds cookies for a different site. The two catalogs keep separate
  sessions on purpose — Cloudflare scopes a clearance to the host that issued it — and images
  now follow the host they came from rather than whichever game is selected.

## 2026-08-09 — v0.8.0 — GP Bikes, the MXB Shop, and a dropzone that takes anything

### Added

- **The app now drives GP Bikes as well as MX Bikes.** First launch asks which game you're
  setting up before anything else, and the game picker lives in Settings from then on;
  picking a title points the whole app — Library, Manage, Presets, Browse and the
  Play button — at that game's folders. The sidebar shows which game you're on. The two
  games keep their folders separately, so
  switching back and forth never asks you to find them again, and a game you open for the
  first time has its folders auto-detected (`Documents\PiBoSo\GP Bikes`, and the Steam
  install under AppID 848050) exactly as first-run setup does. Switching to a game the app
  can't locate lands you on the setup screen, with the switcher still there to get back.
- **GP Bikes' mods tree is read as its own shape.** GP keeps `bikes`, `tracks`, `tyres`,
  `misc` and a `rider` folder laid out differently from MX Bikes': helmets and riding-style
  `animations`, with boots, gloves and protection baked into the rider model rather than
  picked separately. The Library lists riding styles as their own category and no longer
  offers goggles, boots or protection for a game that has no concept of them.
- **Browse serves GP Bikes from gpb-mods.com.** The same catalog client, pointed at the
  matching site — Race and Kart tracks, New Bikes, Liveries, Sounds, Rider Models, Suit
  Paints, Helmets and Helmet Models, plus Plugins, Tools and Menu Backgrounds. Each site
  keeps its own cookie jar, since a Cloudflare clearance only works on the host that issued
  it.
- **FrostMod's live mod reload now works for GP Bikes.** The status panel, the reload button
  and the watch-the-folder auto-reload are all available when GP Bikes is the active game —
  they were hidden before because FrostMod only knew about MX Bikes. The app launches it
  with the game it's driving and the folder that game's mods live in, which is what makes it
  attach to the right process and read the right files. This needs **FrostMod v0.11.0 or
  newer**: v0.10.0 attaches to GP Bikes but reloads using MX Bikes' internals, which crashes
  it, so the app won't run that build there and updates you to one that works.
- **Presets read the slots a profile actually has.** Rather than assuming MX Bikes' fifteen,
  the editor reads the sections out of the profile's own `profile.ini` and shows those. GP
  Bikes profiles get their riding-style slot, and don't get pickers that would write nothing.
- **A Shop tab that browses the mxbikes-shop.com catalog.** The store hands us its whole
  catalog as one JSON document, so the app fetches it once and does the searching, filtering,
  sorting and paging locally — browsing is instant and keeps working with the network down.
  Search by name, creator or category, filter down the store's own category tree (picking a
  parent includes everything under it), sort by recently updated, price or discount, and flip
  on **On sale** to see only what's actually discounted right now. Discounted items show the
  normal price struck through beside the live one with a percentage badge, including the
  awkward case of an item that has both a price *range* (a paint, or a paint plus the PSD)
  and a sale on it. Genuinely free downloads say **Free** rather than "$0.00", which is a
  different thing from the pay-what-you-want items that merely start at zero. The store's
  catalog carries no sale end dates, so the half-hourly conditional refresh is what keeps a
  finished sale from being shown forever — it corrects itself in the background without anyone
  pressing anything, and where an end date ever does appear it's honoured against the clock.
  A catalog served from cache says how old it is, and one that's days old says so in a way you
  can't wave away. This is browse-only: **Buy** opens the product page in your own browser, and
  nothing here installs or purchases anything.
- **Shop items now show the store's own description.** The catalog started carrying them
  today — every one of its 1311 products, screenshots and all — and the detail page shows it
  under **About**, the same way a Browse mod's description reads.
- **The whole window is a dropzone.** Drag anything MX Bikes onto the app — a `.zip`, `.rar`
  or `.7z`, a bare `.pkz` or `.pnt`, an already-extracted folder, or a fistful of all of them
  at once — and it works out what each one is, where it belongs, and shows you the list
  before anything is written. A mixed archive becomes one row per mod rather than one verdict
  for the lot, and a dropped folder is read where it lies instead of being copied twice.
- **Content is identified by what's inside it, not by its name.** A bike by its `.ini` + `.cfg`
  pair, a track by its `.map`/`.trh` files, a sound set by `engine.scl` + `sfx.cfg`, a livery
  by the textures it carries — a paint that covers `rider` is an outfit, one that covers
  `framecompletemap` is a bike livery. Each row says which signal identified it.
- **Rider outfits and gear get a real destination.** An outfit goes to
  `riders/default_mx/paints` and gloves to `riders/default_mx/gloves` — profiles MX Bikes
  always ships, so the paint loads. Helmet, boot and protection paints land on the only model
  of their kind when there is exactly one; with none or several, nothing in the file picks
  between them, so the row asks.
- **Every row can be re-filed before installing.** Identifying content correctly is not the
  same as knowing where you want it kept, so each row offers that category's existing folders,
  its root, and a free-text box for a folder that doesn't exist yet. A bike keeps its own
  folder wherever it's filed — choosing "MX2" means `MX2/<Bike>`, not a bike's configs
  scattered loose.
- **You see what it will replace.** Every row reports how many files it will write and,
  expandable, exactly which existing files it would overwrite — so re-dropping an updated mod
  no longer silently replaces a bike's configs. Nothing installs until you press Install, and
  rows can be unticked individually.
- **Opening a paint in 3D now shows the model it was painted for, wearing it.** Click a
  livery, a helmet paint or a goggle paint and the viewer loads the bike or helmet it belongs
  to and selects that paint in the picker, instead of draping the textures over a stock body
  that was never the shape they were drawn against. A paint whose model isn't installed still
  previews the way it did before.
- **Thumbnails are cached on disk, and downscaled to the size they're drawn at.** Both
  catalogs previously put remote image URLs straight into the page, so every scroll through
  the grid re-downloaded the same images — and neither store offers a thumbnail size, so a
  card roughly 300px wide was being handed a 1000–1280px original weighing about half a
  megabyte. Images now go through an on-disk cache served over the app's own URL scheme,
  which keeps lazy loading and the webview's native image cache intact, and grid thumbnails
  are resized on the way in: a page of cards dropped from ~12 MB to ~2 MB, about 85 KB per
  card instead of 490 KB. Transparency is preserved, and each size is cached separately so
  opening an item still shows the full-resolution screenshot. Capped at 256 MB, evicted
  oldest-first, and restricted to the two catalog domains.
- **Proton Drive downloads.** `drive.proton.me` links are now recognised and labelled as
  Proton Drive, and a mod offering one alongside another mirror prefers the other. Proton
  shares are end-to-end encrypted — the key lives in the part of the URL that never
  reaches the server — so they can't be fetched automatically; picking one now opens the
  guided "download it, then choose the file" flow instead of downloading the web page and
  failing later with "couldn't determine the archive type".
- **Beta builds now say they're beta**, next to the version in Settings → About. The badge
  keys off a semver pre-release suffix, which is the same thing the release workflow uses to
  mark a build as a pre-release, so the two can't disagree.
- **Paint sync.** MX Bikes never transmits custom content: a remote rider renders using
  whatever file on *your* disk happens to match the name they picked, so a full grid shows
  up in default liveries. The game can't tell us what they picked either — its plugin API
  carries rider names, bikes and lap data, and no paint field at all. So the loop is closed
  outside the game. Your app publishes what your rider is wearing; every other app pulls it
  back and installs it. Paints are content-addressed by SHA-256, so twenty riders sharing a
  livery is one stored object and nineteen uploads that never happen, and a second sync
  installs nothing it already has.

  Everyone on the server needs the app for this to work — that's inherent, not a limitation
  we chose.
- **Riders are identified by their MX Bikes GUID**, not just their rider name. A name is
  free text you can change between sessions and two people can pick the same one; a GUID is
  stable per install, and the dedicated server writes it next to the name on every
  connection. The agent reads the server's own log to know who is actually connected —
  which turns out to be a far easier route to a live roster than decoding the live-timing
  UDP feed, since the game's plugin API exposes no GUID for anyone but yourself. Claiming a
  GUID is first-come, so nobody can assert someone else's identity and have their paints
  served under it. Rider-name matching stays as the fallback until a GUID is supplied.
- **A Servers tab that manages the dedicated servers you run.** Start, stop and restart the
  game on a host, see whether it's up, how long it's been up, how many times it came back on
  its own, and switch the track — all without an RDP session or a shell. Each server is added
  with its agent address and token, and its status refreshes while the tab is open.
- **`mxb-agent`, a supervisor that runs on the game host** (`server-agent/`). It **owns** the
  `mxbikes.exe` process rather than managing whatever happens to be running, and that
  ownership is what makes the rest work: exit detection comes from the child handle instead
  of polling the process table, so a server that crashes is **brought back automatically**;
  "restart" isn't a race between a kill and someone else's respawn; and a reboot that starts
  the agent starts the game with it. A deliberate stop is suppressed, so the watcher doesn't
  fight you by reviving a server you meant to shut down.

  The app talks to this agent, never to a cloud provider — a desktop app that shipped
  provider credentials could create infrastructure on any machine it ran on. What it holds
  instead is a bearer token for one server you already administer.

  Settings changes patch the server's `.ini` in place, exposing only `track`, `name` and
  `maxclient`, and the game is restarted afterwards because it reads its `.ini` only at
  startup.

  Note the agent speaks plain HTTP, so its token crosses the network in clear. Terminate TLS
  in front of it, or keep it on a private network, before exposing it to the open internet.
- **Join a server straight from the app.** A new *Join a server* button in the sidebar takes
  a server address and starts MX Bikes already connected to it, rather than launching the
  game and leaving you to find the server in the in-game WORLD list. The game has carried an
  undocumented `-directconnect` flag all along — PiBoSo documents only `-dedicated` and
  `-clientport` — which reads the address from the argument that follows it. A bare host gets
  the dedicated server's default port, 54210.

  The address is validated in the Rust command rather than in the UI, because it ends up on
  the game's command line: anything that could smuggle a second argument past us — embedded
  whitespace, a leading `-` — is rejected there, so a pasted address can't quietly turn into
  a different flag. The connect flag is only read at startup, so asking to join while MX
  Bikes is already running says so instead of appearing to work.
- **An Experimental switch in Settings**, off by default, gating both of the above. They
  talk to a live service and write files other players uploaded, so they're opt-in rather
  than something you find by accident. `MXB_EXPERIMENTAL=1` turns them on for a single run
  without touching your saved settings — and the switch says so rather than looking stuck.

### Changed

- **The Library's 3D button says what it does.** The bare square on each row is now a
  labelled **View in 3D**.
- **Settings spells out which folder to pick.** The app wants your MX Bikes folder — the one
  holding `mods` and `profiles` — not the `mods` folder inside it, which is one click deeper
  in the picker and easy to land on. The setting now says so, and picking `mods` by mistake
  quietly resolves to the folder above it (Settings says which one it took) rather than
  leaving you with a library that scans nothing and a path that looks perfectly reasonable.
- **Features that don't apply to GP Bikes are hidden rather than half-working.** FrostMod
  is a compiled MX Bikes plugin, so its sidebar panel and settings section are hidden for
  GP Bikes and instant profile refresh is shown disabled with the reason. The 3D preview
  (Locker and Rider) and Manage are MX Bikes only for now; the overlay and the guided tour
  follow the same gating, so neither offers a view the main window doesn't.
- **Existing MX Bikes setups are untouched.** A `config.json` written before this release
  opens as the MX Bikes config it always was, with the same folders; preset share codes are
  unchanged. Applying a preset no longer creates `profile.ini` sections that the game
  doesn't use.
- The signed-in "All My Downloads" page moved to `MyDownloads.tsx` and the `shop` route now
  goes to the new catalog. That feature is intact and still hidden from the sidebar.
- **Placement decides once, then acts.** Split `place_mod` into `plan_placement` (decide) and
  an apply step driven by a single enumeration of the files to write, so the destination shown
  in the review sheet is by construction the destination written to disk. Existing placement
  behaviour and all of its tests are unchanged.
- **Identifying a `.pkz` no longer reads it.** The question is answered from the archive's
  file list alone; it used to parse the `[info]` block and decode and rescale the preview
  image, which on a large track was seconds of work before anything appeared on screen.
- **Staging directories are per-operation.** They used to be one path per process, wiped on
  entry — safe only while installs were strictly serial. A staged drop awaiting review would
  have had its files deleted by the next one.
- **The Shop opens faster.** Descriptions are 3.1 MB of the catalog's 4 MB, and every one of
  them was being cleaned up for display the moment the catalog loaded — before the grid could
  paint, for 1311 products of which you open maybe two. That work now happens when you open an
  item.
- **The game picker moved out of the folder setting.** MX Bikes / GP Bikes now sits in its own
  **Game** card at the top of Settings, above the folders it scopes, instead of inside the
  card whose own title it changes. Builds that know one title don't show it at all.
- **Switching to a game you haven't set up says what to do.** The folder row read a bare "Not
  set" next to a **Change…** button; it now reads *Select a folder for GP Bikes* next to
  **Set…**.
- **FrostMod builds that aren't safe on the current game are no longer offered for it.**
  FrostMod v0.10.0 is the first that attaches to GP Bikes, but its mod reload runs MX
  Bikes' internals there and takes the game down the first time it's used. On GP Bikes the
  app now requires v0.11.0 or newer, updates to it automatically, and says so instead of
  starting a build that would crash. MX Bikes is unaffected — every FrostMod ever released
  was built for it.
- **"Join a server" is behind the Experimental toggle.** It launches the game with an
  undocumented connect flag, so it belongs with the rest of the unfinished multiplayer surface
  rather than being something you find by accident.

### Fixed

- **GP Bikes suits go where GP Bikes reads them.** Every rider install landed in `mods/rider`
  itself — the game never opens that folder, so a suit you'd just installed was nowhere in
  the game. Suit paints now default to `riders/<your rider model>/paints`, rider models to
  `riders`, helmet paints to `helmets/<model>/paints` and riding styles to `animations`,
  which is exactly the set the game's loader reads and nothing else.
- **The rider picker offers your game's folders, not the other one's.** GP Bikes was being
  shown MX Bikes' `boots`, `protections`, gloves, goggles and `default_mx` rider — none of
  which exist there — while `riders` and `animations` were missing entirely. Each title now
  lists its own, and the folder you last picked is remembered per game.
- **A suit paint knows which rider model it's for.** gpb-mods files suits under the model
  family they fit — Modern 1, Modern 2, MGP 21 — and that now picks the installed model,
  instead of falling back to whichever folder you used last.
- **Quick-install stops dumping rider mods in the root.** One-click and bulk installs from
  the Browse grid never asked the rider logic at all, so a helmet, kit or suit installed that
  way ignored every gear folder. Both games.
- **A dropped GP suit isn't filed as boots.** GP's suits carry the boots' textures because
  the boots are part of the rider model, and the drop classifier read that as a boot paint —
  aiming it at a folder GP Bikes has no loader for. Suit, outfit and arm textures now read as
  the rider's body, and gear hints for folders your game doesn't have are ignored.
- **A dropped protection paint goes to `protections`.** The drop route was still aiming at
  the old singular spelling the game stopped reading.
- **Protection is drawn the right way up.** Every piece in the slot rendered on its side: the
  viewer assumed protection was authored the way the rider's body is, and it isn't — it takes
  the same up-axis as a helmet, turned a quarter turn about it. Read off the meshes rather
  than assumed, and checked against the game's own chest protector and neck brace, a tactical
  vest, a Leatt, long hair and two chains. The library's quick-view had the same fault and now
  faces a piece forward too.
- **Installed protections show up at all.** The game keeps them in `mods/rider/protections`;
  the app looked in — and installed to — `protection`, so nothing you dropped in the game's
  folder was offered in the picker, and nothing the app installed was visible to the game.
  New installs go to the game's folder; the old one is still read, so anything already there
  keeps working.
- **A protection set wears all of its pieces.** The game's own "Full" is a chest protector
  *and* the neck brace worn with it, and only one of the two was drawn — a different one from
  one run to the next. Every piece a mod declares is now drawn, each bound to its own mesh's
  textures.
- **Stock protection isn't a grey shape any more.** "Full" and "Neck" ship no paint of their
  own, and the loader had nothing to dress them in; they now wear the texture baked into their
  mesh, the same way a paintless mod already did.
- **Chains hang where they belong.** A mesh whose geometry is a single group was placed twice,
  which put a chain 35 cm below the rider and off to one side — most of the protection
  category is chains. Gear now lands exactly on the bounds its own file states.
- **A protection that ships sealed files loads out of a `.pkz` too**, not only out of a folder.
- **The expanded 3D preview gives the model the window.** The title bar was taking half of it,
  because the dialog laid its two rows out as an even grid.
- **Paint folders shared between models with a junction or symlink are read again.** If you
  keep one set of liveries and point several rider models at it — `mklink /J` on Windows, a
  symlink on Linux and macOS — the app walked straight past the shared folder and showed
  nothing in it, while the game loaded it fine. The only way to use the app was a copy of
  every rider and glove paint per model. It now follows the link, so one folder can serve
  all six of your rider models, and the paint is listed under each of them.

  The cause is the same everywhere it bit: a junction is a *link*, and a directory listing
  reports it as one rather than as a folder, so a scan that trusted the listing never
  looked inside. That affected every content scan, not just paints — the Library, Manage,
  the mod-detail panel, preset bundles and paint sync all shared it.
- **A content folder that lives on another drive and is linked into place is scanned.** The
  split layout — `mods\tracks` (or `bikes`, or `rider`) junctioned to somewhere with room
  for it — used to come up empty.
- **Auto-reload notices changes made behind a link.** A recursive watch stops at a
  junction, so dropping a paint into the shared folder never pulsed FrostMod. The folders
  those links point at are now watched too, and a change in one names every mod pointing
  at it.
- **Bundling a preset whose gear folder contains a link no longer fails.** The linked
  folder's contents are copied into the bundle as real files, since the far end of your
  junction doesn't exist on the machine that opens it.

Extracted archives are deliberately left alone: a link inside a download you didn't make is
still refused, which is what stops an archive writing outside the folder it unpacks into.

## 2026-08-08 — paints preview on their own model, and helmets bind their goggles right

### Added
- **Opening a paint in 3D now shows the model it was painted for, wearing it.** Click a
  livery, a helmet paint or a goggle paint and the viewer loads the bike or helmet it belongs
  to and selects that paint in the picker, instead of draping the textures over a stock body
  that was never the shape they were drawn against. A paint whose model isn't installed still
  previews the way it did before.

### Changed
- **The Library's 3D button says what it does.** The bare square on each row is now a
  labelled **View in 3D**.
- **Settings spells out which folder to pick.** The app wants your MX Bikes folder — the one
  holding `mods` and `profiles` — not the `mods` folder inside it, which is one click deeper
  in the picker and easy to land on. The setting now says so, and picking `mods` by mistake
  quietly resolves to the folder above it (Settings says which one it took) rather than
  leaving you with a library that scans nothing and a path that looks perfectly reasonable.

### Fixed
- **Helmets whose goggles came out wearing the helmet's paint.** The Bell Moto 10 packs are
  the clear case: shell, tear-off, lens and goggle frame each ended up in the wrong texture,
  the goggle worst of all. Three faults behind it, all in how a model's textures are counted
  and matched:
  - A helmet needn't ship the sheet its paints replace, and the Moto 10 doesn't — it names
    it and leaves the pixels to the `.pnt`. That slot was going uncounted, so every piece
    was drawn from its neighbour's texture.
  - A one-character texture name (the Oakley pack calls its goggle sheet `O`) was skipped
    entirely, sliding everything after it by one.
  - Which pieces are the goggles was decided from their names, and a helmet names its
    goggle group after the goggle it ships — `Armega`, `Airbrake` — not "goggles". It is now
    decided by which paint supplies the texture the piece is drawn from, which is the mod's
    own answer.
- **Pieces no paint covers keep their own look.** A tear-off film, a visor, anything an author
  baked into the mesh and left out of the `.pnt` used to have the shell's paint stretched
  across it.
- **A "Stock" option that showed a helmet in the wrong texture.** It's offered only where the
  mesh really carries the sheet that side's paints replace.
- **A config written by an older build lost track of which game was active.** Builds that
  predate multi-game support read the config fine but rewrite it without `activeGame` and
  `games` — so running one once (a downgrade, or the shipped app alongside a newer build)
  erased the choice while leaving the folder pointing at that game. Defaulting to MX Bikes
  there would drive a GP Bikes folder as an MX Bikes one; the game is now re-derived from
  the folders instead — the install folder's executable if there is one, otherwise the
  user folder's name.
- **Switching to a game you don't have installed opened an empty dashboard instead of
  the setup screen.** The app adopted `Documents\PiBoSo\<game>` whether or not that
  folder existed, and a non-blank folder reads as "configured" — so you got a working UI
  scanning nothing. A folder is now only adopted if it's really there, a saved folder
  that has since been deleted or moved is re-detected rather than trusted, and setup says
  so plainly when it can't find one instead of silently returning you to the same screen.
- **The UI named MX Bikes while driving GP Bikes** — "Launch MX Bikes", "MX Bikes is
  running", the install-folder settings and the overlay's status line among them. Strings
  now say which game is actually active.
- **Switching games left the previous game's content on screen.** Library, Manage and the
  rest load their data when they first appear, so switching titles swapped the folders
  underneath them without refreshing anything — most visibly Manage, which kept listing
  the MX Bikes mods. Switching now restarts those views from scratch.
- **Pages named the wrong site.** "View on mxb-mods.com", the missing-download note and
  the tour all said mxb-mods.com regardless of which catalog was actually being browsed.
  They now name the site they link to.
- **"FrostMod will hot-reload the track list" was shown for GP Bikes,** which has no
  FrostMod build and so was never going to reload anything. That title now gets the
  instruction that's actually true — restart the game to pick the new content up. The
  guided tour likewise no longer walks through steps for features the active game hides.
- **The mxb-mods.com fetch window is properly hidden now.** When Cloudflare refuses the app's
  own downloader, Browse re-runs the request inside a WebView parked on the site — and that
  window was built one pixel wide and thrown 32,000 pixels off the desktop rather than hidden,
  because a hidden window was thought to risk having its timers throttled. Off the desktop
  still leaves a real window behind, though: the system lists it, and it can be surfaced with
  no titlebar to close it by. It's built hidden outright now. The throttling that was being
  avoided isn't reachable that way — the webview inside keeps its own visibility, and that is
  what the browser engine reads — so Browse behaves exactly as before, minus the window.
- **A hostile archive can no longer write outside the staging folder.** `.7z` extraction
  joined entry names to the destination without filtering `..`; `.7z` and `.rar` extractions
  are now swept for escapees (symlinks included), which deletes them and fails the install.
- **A destination can no longer climb out of the MX Bikes folder.** Path segments are checked
  for `..` before any write, and the resolved targets are verified to sit under `mods/`.
- **A dropped bike folder keeps its own folder.** A bike shipped without a `paints/` subfolder
  had its `.ini`/`.cfg` scattered loose into `mods/bikes` instead of `mods/bikes/<Bike>/`.
- **The screenshots inside those descriptions were broken frames.** The store's CDN turns away
  any request that doesn't come from the store itself, and the app's window asks under its own
  name, so every embedded shot was refused where it stood. They now come through the same
  on-disk image cache the grid and gallery already use, which fetches them from the app's own
  side rather than the page's: they load, they're resized to the width they're actually drawn
  at, and they're kept rather than re-fetched every time you open the item. The store's second
  image host is included, which a few dozen products embed from.
- **A link inside a description replaced the entire app with a website.** These descriptions
  carry real links — the store's alone hold about 1250, to Discord, YouTube and the store —
  and the app window has no address bar or Back button to escape with. They now open in your
  own browser and leave the app where it was. Browse descriptions had the same fault and are
  fixed with it.
- **The overlay's empty frame left sitting over the game.** Clicking back into MX Bikes with
  the overlay open stopped drawing the panel but kept its window there — a box over the game
  that still swallowed clicks. The overlay now closes itself when you click away, to the game
  or to anything else, and the hotkey brings it straight back. Its own file picker doesn't
  count, so importing a mod from the overlay no longer risks closing it.
- **FrostMod now reads the mods folder of the game you're actually playing.** It was told
  which game to attach to but not where that game's mods live, and its own default was MX
  Bikes' folder whatever it attached to — so on GP Bikes its track manager, inactive-tracks
  store and model swap all worked against MX Bikes' folders. The app knows the real folder
  (including a moved one), so it now sends it.
- **Switching game restarts FrostMod.** FrostMod reads which game to watch once, at launch,
  and the app skips starting one when a FrostMod is already running — so switching to GP
  Bikes left it waiting for MX Bikes forever while the status pill still read "running".
  This also clears a FrostMod the app didn't launch, which is the case that made it look
  like nothing was wrong.
- **Helmet and boots paint lists showed one source and hid the rest.** A gear model can carry
  its paints in three places — packed inside its `.pkz`, loose in a folder of the same name
  beside it, or shipped with the game — and the picker stopped at whichever it found first.
  So a mod installed as a `.pkz` offered only the paint pack you'd added next to it and none
  of its own, a mod installed as a folder offered only that folder, and the stock helmet and
  boots offered nothing the game ships at all. Every source is now merged into one list, with
  a paint that appears in more than one offered once.
- **The Presets tab never asked a model what paints it carries.** It listed only what the
  library scan found loose on disk, which is why the same helmet offered a different set of
  paints in Presets than it did in Rider. Both tabs now read the same list, so they can't
  disagree, and the "slots reference a mod that is not installed" count is taken from that
  same list rather than contradicting the dropdown above it.
- **A paint the picker offered could render as a different one.** With a model installed both
  as a `.pkz` and as a folder, the viewer opened one of the two and quietly fell back to some
  other paint when the name you picked lived in the other. It now looks in both.
- **Boots on the wrong legs.** Which foot went on which side was decided by the two boot
  meshes' lateral centres, which differ by about a centimetre and a half — each foot's own
  asymmetry about the mirror plane it was copied across, not a left-right layout. That made it
  a coin toss settled by how each author happened to build the mesh, so some boots came out
  mirrored, buckles facing inward. The side is now read from the mesh's own node names
  (`boot_l` / `boot_r`), with the old measurement kept for meshes that don't say. The preview
  and the on-body render share the rule, so a boot can't look right in one and wrong in the
  other.

### Notes

- Instant profile refresh stays MX Bikes only. Unlike FrostMod's reload, it calls a
  hardcoded `mxbikes.exe` function offset, and there's no GP equivalent yet.

### Security

- A paint carries the destination it should be written to, and that path arrives from
  another player. It's validated twice — once by the service and again in the app before it
  becomes a real path — because only the second check actually protects a disk. Anything
  with a separator, a `..`, a drive letter, a control character or a non-`.pnt` extension is
  refused outright rather than sanitised: a path we'd have to rewrite is one we don't
  understand. Downloaded bytes are checked against their digest before being written.

## 2026-08-08 — v0.7.1 — Browse works for blocked players, the model-swap crash is gone, and the Rider preview wears a real rider

### Added
- **Helmets, Boots and Protection tabs in a preset's race content.** Next to Tracks and
  Always keep, three panes list the gear models you have installed so you can tick the spares
  worth keeping reachable — picking them by hand instead of leaving it all to what the preset
  happens to name. Anything unticked steps aside for the race; the preset's own gear is kept
  for you either way.
- **Custom rider models show up on the rider.** A rider model is a whole new body mesh, not a
  texture — Rider+ and its variants install as folders under `mods/rider/riders`, and the
  preview never looked there. It read the body out of the game's `rider.pkz` and nowhere else,
  so picking an installed model listed the profile, found nothing to load, and rendered gear
  floating where the rider should be. The body is now resolved from the installed model first,
  loose or packed as a `.pkz`, and falls back to the game's own rider only when no model
  supplies one. A rider packed as `riders/<name>.pkz` is listed in the picker too, as gear
  already was.
- **A rider model wears the kits you already own.** Rider+ ships its `paints` and `gloves`
  folders empty on purpose, because existing gear is meant to work on it. A kit or glove paint
  is now looked for in the chosen profile, then inside its archive, then under the stock
  profiles — by exact name at every step, so reaching further never quietly swaps in a
  different paint. The kit dropdown lists what you own rather than going blank on a fresh
  model.
- **The install picker works out which bike a paint is for.** mxb-mods files every livery
  under a category per bike it fits ("2023 KTM 450 SX-F OEM") — far more precise than the post
  title it used to guess from. Those categories are now read off the post and matched against
  your bikes, so the right one is preselected under "Probably" instead of whichever bike you
  painted last. Checked against the whole catalog: the correct bike comes first for all 107
  OEM models.
- **OEM bikes can be picked as a destination at all.** Their files live inside the game's
  locked archive, so nothing of them is on disk until they're painted and the picker never
  listed them — a paint for one had to have its bike id typed by hand. Bike folders and the
  bike ids in your profile are now offered alongside packaged `.pkz` bikes.

### Fixed
- **Browse loads for players mxb-mods.com was refusing.** Some players got nothing but
  "mxb-mods.com refused the request (403)", and until now the app's answer was to open a
  check window, let Cloudflare's challenge clear, and reuse the cookie it earned. A tester's
  log proved that can't work: the challenge cleared in about a second, the cookie was sent
  correctly, and the site refused us anyway — Cloudflare ties that cookie to the exact
  browser connection that earned it, and the app's own downloader isn't that. So the app now
  moves the *request* into the browser instead of moving the cookie out of it. When
  mxb-mods.com refuses the fast path, the same request is re-run inside a hidden window on
  the site's own page and everything carries on from there, for the rest of the session. The
  visible "Checking with mxb-mods.com…" popup is gone entirely — nothing appears on screen.
  Mod downloads are untouched: they come from MediaFire, Google Drive and MEGA, never from
  mxb-mods.com.
- **Retry works more than once.** Closing the old check window parked it in the tray instead
  of destroying it, which left its name taken, so every attempt after the first failed to
  open one and Retry quietly did nothing for the rest of the session. The shop login window
  had the same fault. Only the main window parks in the tray now.
- **The game no longer crashes to desktop when you pick a bike after swapping a model or
  applying a preset.** Since 0.7.0, swapping a bike's model asked FrostMod to re-apply the
  bike so the new mesh showed without the class-switch away-and-back. FrostMod v0.9.9 does
  that by replaying a bike-load call it captured earlier — using a descriptor the game had
  already finished with, never checking the object that call writes into, and swallowing
  the resulting fault so the game carried on with a half-swapped machine. Nothing looked
  wrong at the time; the crash landed on the *next* bike selected by hand, which is why it
  read as "choosing a bike crashes the game" rather than as anything to do with the swap.
  The app no longer sends that request to any FrostMod below v0.9.11 — the release that
  stops replaying — and a FrostMod whose version it can't read counts as one to leave
  alone, where before an unreadable version was given the benefit of the doubt. Model swaps
  and presets still apply in full; the swapped model now appears when you re-select the
  bike in the garage, and the toast says so instead of promising a live refresh.
- **A preset that swaps a model no longer reports a live refresh it didn't get.** The
  apply toast was derived purely from the paint/gear reload, which never touches the mesh —
  so a preset carrying a model swap said "refreshed live in-game" while the bike on screen
  kept its old bodywork. It now says the paints are live and names re-selecting the bike as
  what shows the model.
- **Race mode now clears the rider gear too.** Applying a race preset narrowed the bikes and
  tracks the game could see and left the rider alone — every helmet, every boot, every
  protection set and every gear livery you have installed still showed up in the game's
  pickers, including the four hundred liveries sitting under the one helmet the preset
  actually names. Manage only ever moved archives and extracted tracks, on the reasoning that
  a loose `.pnt` costs nothing to mount; true, but mounting was never the point — a preset
  that names one paint means the others should be out of sight. Race mode now takes rider gear
  models and liveries out of the way alongside the rest, keeps exactly what the preset names,
  and brings them all back on Restore all.
- **Protection mods now show what they actually look like.** The protection slot is the
  busiest and least conventional one on mxb-mods — chains, necklaces, hoodies, bibs,
  backpacks, hair, the odd pickaxe — and unlike helmets and boots those mods bake their
  look straight into the mesh instead of shipping a `.pnt`. The preview only ever looked
  for a paint, so five of eight real mods pulled off the site came out as a featureless
  grey shape. A piece with no paint to wear now wears the texture its own mesh carries,
  each part bound to its own: a chest protector's shell and straps, or a chain's four baked
  maps, land where the model says they go instead of all sharing one.
- **A protection is drawn at the size it was made.** Every piece was being scaled to a
  fixed fraction of the rider and re-centred on his chest, which inflated a thin necklace
  to the proportions of a full vest and threw away the offset a chain or a hood is
  deliberately authored to hang at. Protection is modelled in the rider's own frame, so
  it's now placed as authored — its own size, its own offset — and the mount an `.hrc`
  names is honoured.
- **Mods that ship sealed loose files load.** A protection folder whose files are sealed
  the way a `.pkz` seals its entries used to fail outright with "no gear mesh found"; those
  now read like any other. Gear also follows the `gfx.cfg` → `.hrc` chain to find its mesh,
  so a mod that names it for the piece (`neckbrace.edf`, `pickaxe.edf`) resolves instead of
  relying on a guess from filenames, and stock gear whose folder doesn't use the slot's own
  mesh name no longer comes up empty.
- **Textures baked in Substance or Blender bind to the right mesh.** Maps exported under
  the toolchain's names — `Vest_Normal` beside `Vest_BaseColor` — were counted as looks in
  their own right, and since material indices count that list, every texture after one slid
  onto the wrong part. That's why the Tactical Vest wore its pouch's normal map.
- **The rider stands up and faces forward.** Rider meshes don't agree on which axis is up: the stock motocross
  rider is authored Y-up, while the supermoto rider and Rider+ are Z-up and arrived lying on
  their back. Every piece of gear is anchored and scaled to a fraction of the body's height,
  so a body on its side measured a quarter of a metre tall instead of a metre and a bit — the
  helmet and boots shrank to specks and sank into the torso, which read as gear that never
  loaded. Standing it up alone left it facing backwards, which matters just as much: the
  viewer nudges the helmet and boots forward, so a rider turned around wears its gear through
  its own back. A body whose longest axis isn't its height is now rolled upright *and* turned
  to face front; one that already stands is left alone.
- **A rider model loads without decoding pixels nobody sees.** Dressing a body in its own
  baked textures used to inflate and re-encode every texture the mesh carried, then throw
  most of them away — skin renders as a flat colour and the name and number planes render as
  nothing at all. On a rider body that decode cost more than parsing the mesh. Only textures
  the viewer can actually draw are decoded now, and they're kept per model so changing a
  dropdown doesn't re-read a 67 MB body.
- **The rider's textures are read off the model instead of memorised.** Which texture a body
  part wears was decided by its material number: 1 was gloves, 2 was the face, 3 and 4 were
  hidden. That is not a rule, it's the stock motocross rider's texture order memorised — and
  no two rider models write that order the same way. The supermoto rider lists its face second
  and its gloves third, so it has been wearing its face on its hands; Rider+ lists its gloves
  first and its suit last, so it would have worn the glove texture over its whole body. Each
  part now binds to the texture the mesh itself says it was drawn against, the same reading the
  bike and gear previews already take. Anything a paint doesn't cover falls back to the
  model's own texture, so a rider that ships no paints — or a model with pieces of its own —
  renders as it was built rather than in flat grey.
- **The Rider preview no longer goes quiet when it fails to update.** If resolving the
  rider hit an error — a missing profile, a gear file the loader couldn't read — the Rider
  tab caught it and did nothing with it. The previous model stayed on screen, deliberately,
  so the preview never blanks; but with no error anywhere that is indistinguishable from a
  pick that genuinely changed nothing, and it made a real fault read as "changing this slot
  does nothing". A failed resolve now raises a toast with the reason, leaves a badge on the
  preview for as long as what you're looking at is out of date, and writes the error to the
  console. The toast fires once per distinct message rather than once per pick, since a
  persistent fault is re-hit on every slot edit.
- **Browse's Cloudflare check works more than once per session.** The clearance window
  closed into the tray instead of closing, which left its name registered for the life of
  the process — so the handshake succeeded the first time and every attempt after it failed
  with "a webview with that label already exists", leaving Retry doing nothing at all for
  the rest of the session. Only the main window parks in the tray now; the clearance check
  and the shop login, which had the same latent fault, close for real, and a rebuild waits
  for the old window to finish tearing down rather than racing it.
- **A paint with one unreadable texture no longer leaves the whole model untextured.** The
  viewer waited for a fixed number of textures to arrive and one that failed to load never
  arrived, so the count never completed and every part stayed grey. A texture that can't be
  read is now skipped on its own, and the rest of the paint still shows.
- **A paint dropped on a bike's root folder no longer vanishes.** MX Bikes only loads liveries
  from `<Bike>/paints/`, but the picker also offers the bike's root (where sounds and model
  swaps go) and would happily install a `.pnt` there — the install reported success and the
  paint never appeared in game. It's now redirected into that bike's `paints/`.
- **The install progress steps read as English again.** The Resolve → Download → Extract →
  Place → Reload chain printed its raw translation keys (`modDetail.stageResolve`) in every
  language — the labels were the only `TKey` in the app rendered without going through `t()`.
  All five locales already had the strings.
- **Tracks default to a folder you already use instead of the root.** Once the tracks library
  has any folder, the first one is preselected rather than dumping another `.pkz` loose at the
  root. Applies to Browse installs and to MX Bikes Shop purchases, which always went to the
  root.

### Changed
- **The 3D viewer stops eating the machine.** Every texture a preview showed was compressed
  to a PNG and then base64'd into a text blob before it could cross to the viewer — seconds
  of every core per bike, and a multi-megabyte string that then lived in the Rust cache, the
  message to the frontend and the browser heap all at once. Worse, each paint carried its
  own copy of the model's base textures, so a bike with several liveries held the same
  pixels over and over. The pixels now stay put and the viewer is handed a reference,
  fetching the raw bytes over a binary channel only for the paint it is actually drawing.
  Nothing is encoded, nothing is turned into text, and a paint costs a handful of bytes
  instead of a copy of the bike.
- **The viewer no longer redraws a parked model 60 times a second.** Nothing in the scene
  moves on its own, but the canvas was rendering continuously anyway, shadows and all — and
  the Rider tab keeps one on screen for as long as that page is open. It now draws only when
  something actually changes: you move the camera, a texture arrives, the model is reframed.
  Rendering also stops oversampling to twice the screen's pixels for a preview-sized model.
- **Switching paint no longer rebuilds the bike.** Changing livery threw away every part's
  geometry and re-uploaded the whole model to the graphics card just to swap which image it
  wore. Geometry and paint are now built separately, so a paint change only changes the
  paint.
- **The viewer's caches have a ceiling.** Parsed meshes were kept for the life of the app
  and never released, and the bike cache emptied itself wholesale on its seventh entry —
  throwing away the model you were looking at along with the rest. Both now keep the most
  recently used and drop only the coldest, and a dropped bike releases its texture pixels
  with it.
- **Protection is no longer hidden by default in the Rider tab.** It was, back when it
  rendered as a grey blob spanning the whole torso.
- **When mxb-mods.com refuses us, the log now says enough to act on.** Browse failing with
  "mxb-mods.com refused the request (403)" wrote nothing to the log beyond whether the check
  window earned a cookie — the request that was actually refused went unrecorded, so a report
  of it and a screenshot of it carried the same information. A refusal now logs which endpoint
  was blocked (the catalog API and the rendered mod page sit behind different Cloudflare
  rules), Cloudflare's `cf-ray`, `cf-mitigated` and `retry-after` headers, the block reason
  from the response body, and which cookies the request actually carried — by name, never by
  value. The retry is narrated too, so the log distinguishes the two ways this fails: never
  earning a clearance, versus earning one in a real browser and being refused anyway, which
  points at the HTTP client's TLS fingerprint rather than at anything a cookie can fix.
- **The 403 dialog carries a reference id.** The `cf-ray` of the refused request is appended
  to the error, so a screenshot alone is enough to identify the block.
- **Two silent failures now speak up.** A catalog response of 400 that isn't "you paged past
  the end" used to render as an empty listing, and a mod page that yielded no downloads
  without being a Cloudflare interstitial said nothing at all. Both are logged.
- **`MXB_LOG=debug` traces every mxb-mods.com request.** Off by default, because search runs
  on each keystroke and a line per keystroke would bury the failure worth reading.
- **Release binaries are stripped and hardened against reverse-engineering.** Added a
  `[profile.release]` that strips the symbol table from every platform's artifact, builds with
  fat LTO + a single codegen unit (functions inlined/merged so a decompiler can't recover clean
  structure), and aborts on panic (no unwind tables). `opt-level` stays at 3 so the viewer's hot
  paths aren't sacrificed. On Windows this also means no PDB is produced. Self-update is
  unaffected — the updater signs file content after the build.
- **Sensitive endpoint paths no longer appear in a `strings` dump.** Wired in `obfstr` and
  XOR-obfuscated the runtime-built API paths and upload/download URLs (WordPress REST/admin-ajax
  paths, pixeldrain upload, Google Drive resolver). Public host bases stay as-is — they're
  visible in network traffic regardless and are bound into `const` config.
- **Source-level format hints kept out of the public repository.** Simplified the `flate2`
  dependency note and stripped the implementation comments from the `.pnt` decoder, so the
  committed source no longer documents on-disk container internals. Comment-only change —
  code, tests, and behavior are unchanged.

## 2026-08-07 — v0.7.0 — Race mode, an in-game overlay, and six languages

### Added
- **Race mode, and mods you can switch off.** MX Bikes mounts every archive in your mods
  folder at startup, so a big library is paid for on every load — even though a race needs
  one track, one bike, one gear set and a support pack or two. Give a preset the track it's
  ridden on, pin the packs that have to stay, and **Race mode** puts the preset's look on
  *and* takes everything else out of the game's way in one action. The paint, gear and model
  swap come from the loadout automatically, so the only things to pick by hand are the ones
  a loadout can't express. Nothing is deleted — disabled mods move to
  `<MX Bikes>\mxbapp_disabled`, mirroring the folder they came from, and **Enable
  everything** puts each one back in the exact path it left. The new **Manage** section does
  it by hand too: a switch per mod, bulk enable/disable of whatever the filter shows, and
  delete straight to the recycle bin. It's in the sidebar and in the overlay, so the next
  race can be lined up without leaving the game. Loose paints, model-swap sets and sound
  folders are left alone — they aren't what a load waits on.
- **An in-game overlay, on a hotkey.** Ctrl+Shift+X (rebindable in Settings → In-game
  overlay) brings Presets, the Locker and Browse up over MX Bikes in a floating panel; Esc
  hands control straight back to the game, and **Open full app** beside it switches to the
  main window instead, for Rider, the Library and Settings. It's the same UI as the main
  window, and it pays off because presets and model swaps already apply to a *running* game
  — pick a gear set from the pits and it's on you, no restart. One limit: nothing can draw
  over a game in exclusive fullscreen, so run MX Bikes borderless or windowed. Settings →
  In-game overlay says whether the game is running, offers **Show overlay now**, and names
  the reason if the shortcut didn't bind (another app owning the combo is the usual cause).
- **New versions show what's new in them.** An update used to land silently — the banner
  said a version was available, the app restarted, and the same screen came back, which is
  no way to find out about a feature you have to know a shortcut to use. After an update
  the app now shows the release's headline feature, a line each for the rest, and a link to
  the full notes. Once per version, never on a fresh install, and re-openable from
  Settings → About & updates → What's new.
- **MXB App speaks six languages** — English, Italian, Spanish, French, German and
  Brazilian Portuguese. Pick one under Settings → Appearance, or leave it on `System` to
  follow the OS. Every screen, dialog, toast and empty state is covered, and the wording
  follows what the community actually says: `mod`, `setup`, `preset` and `Stock` stay as
  loanwords, while gear is translated (`casco`, `casque`, `Helm`). Dates follow the app's
  language too, so picking Italian doesn't leave half the UI in English.
- **Browse can sort by what people actually ride.** New sort next to the category filters:
  **Most popular**, **Popular this month**, **Popular this week** (by views on
  mxb-mods.com) and **Oldest**, for digging back to the 2019 originals — instead of being
  locked to newest-first, which buries a track thousands of people ride under whatever went
  up this morning. The popular listings can't be searched, so they step aside while you're
  typing in the search box.
- **Star ratings on browse thumbnails.** Cards now carry the mxb-mods.com score — stars,
  average and vote count — so a well-rated mod stands out before you open it. Unrated mods
  show nothing rather than five empty stars, and ratings load after the cards appear, so
  browsing never waits on them.
- **A Play button that launches MX Bikes.** It's in the sidebar on every tab, and reads
  "MX Bikes running" while the game is up so it can't start a second copy. Windows launches
  the game directly — Steam copies and standalone alike — and Linux hands off to Steam,
  since a Proton install is Steam's to start.
- **A model swap now shows up in-game straight away.** Applying a swap in the Locker, or a
  preset that carries one, re-applies the bike you have selected — no more switching bike
  class away and back to see it. Needs FrostMod and the **Instant refresh** setting.
- **The 3D preview offers a gear model's stock paint, not just its liveries.** A helmet or
  boots that ship liveries had no way back to their own look. "Stock" now leads the paint
  list whenever the mesh carries a texture, with a separate entry for a helmet's goggles.
  Preview only — the game names a `.pnt` in your loadout and has no word for "the model's
  own look".

### Fixed
- **Every bike now paints the parts a paint is meant to reach.** This is the third pass at
  the same bug, and the first that goes at what was actually wrong. A part's material was
  being looked up in a table read from the top of the mesh file, treated as the model's
  one and only table. It isn't a model-wide table at all — it is simply the *first* node's,
  because that node's geometry starts exactly where it ends. **Every part carries its own**,
  and a material id means nothing outside the part it belongs to. Reading one part's ids
  through another's put the blank number-plate texture — the one the game composites race
  numbers onto, which no paint can touch — over real bodywork: the Suzuki RM250 and RM125
  wore it on the fork lowers, triple clamps and both levers, the Honda CR500AF on its entire
  swingarm and front end, the Husqvarna TC 125/TC 250 on the fork guards, chain guard and
  front bodywork. Across the 53 stock bikes it covered about 124,000 triangles of bodywork;
  it now covers about 4,900, all of it geometry the mesh itself marks as number plates.
  Bikes that share a part with another bike — much of the KTM, Husqvarna and GasGas range —
  now bind that part identically on every one of them, where 9 such parts previously
  disagreed.
- **Swingarms and chain guards wearing each other's texture.** Where one mesh group holds
  several materials, the ids were assumed to count upward from the group's first. They
  don't — each range names its own. On the Husqvarna FC 250 and FC 350 that swapped the
  swingarm body onto the plastics sheet and its chain guard onto the metals one, against
  fourteen sibling bikes carrying the identical part the right way round.
- **Bikes no longer look different from one launch to the next.** Choosing between two
  readings of a material meant scoring a part's UV layout against the textures, and the
  backdrop colour that scoring rested on was picked by iterating a hash map — so tied
  colours resolved differently on each run, and sometimes twice within one run. Six bikes
  bound parts differently between launches; on the Triumph TF 450-RC that was the whole
  20,570-triangle frame and engine going blank on some runs. With one reading of a material
  id there is nothing to score and nothing to guess: the scoring machinery is gone.
- **The Rider preview no longer goes quiet when it fails to update.** If resolving the
  rider hit an error — a missing profile, a gear file the loader couldn't read — the Rider
  tab caught it and did nothing with it. The previous model stayed on screen, deliberately,
  so the preview never blanks; but with no error anywhere that is indistinguishable from a
  pick that genuinely changed nothing, and it made a real fault read as "changing this slot
  does nothing". A failed resolve now raises a toast with the reason, leaves a badge on the
  preview for as long as what you're looking at is out of date, and writes the error to the
  console. The toast fires once per distinct message rather than once per pick, since a
  persistent fault is re-hit on every slot edit.
- **Bikes wearing the wrong texture on their bodywork.** A part's material was matched to
  the texture list in whatever order the exporter wrote it, which only works on bikes
  written in material order. The Kawasaki KX250/KX450 wore their blank number-plate texture
  over the whole bike, so an installed paint changed nothing visible; the Yamaha
  YZ125/YZ250 had chassis and engine swapped. The model's own material table now decides,
  and where the two readings disagree the mesh breaks the tie per part — which keeps the
  KTM 125 SX on its plastics.
- **The front fender and fork guards rendering in bare metal.** One mesh group can hold
  several materials — a fork leg and the plastic guard on it — and all of them wore the
  first one's texture. Each range now binds its own.
- **Goggles: switching a lens now reaches the model.** Two faults stacked: the preview
  watched every rider slot except the goggles, so a new lens only showed once you touched
  some *other* slot — and even then it was worn by nothing, because the goggles were
  identified by mesh-group name, and a helmet's goggles are as often called `mask` or sit
  in a node with no groups at all. The mesh's own materials now say which piece draws from
  which texture, with names as a hint rather than the whole story. Goggle paints that ship
  apart from the helmet are loaded too, and the game's free helmets — which never loaded a
  goggle paint at all — now wear one like an installed helmet does. Gear this still doesn't
  cover is being worked on; if a lens won't take, the log now names the paint it couldn't
  find, which is the thing to send along.
- **The overlay shortcut no longer defaults to Discord's mute key.** Ctrl+Shift+M is
  Discord's default push-to-mute; Discord registers it globally and gets there first, so on
  many machines the overlay hotkey never bound — invisibly, since a shortcut that was never
  registered has nothing to report when you press it. The default is now **Ctrl+Shift+X**,
  and an install still carrying the old default is moved across on next launch. A combo you
  picked yourself is left alone.
- **The Locker stops claiming a swap "Refreshed live in-game" when it didn't.** The note came
  from the look-loader call succeeding, which says nothing about whether the mesh reloaded.
  Model and sound swaps now report separately, and the model note says what actually
  happened: refreshing, FrostMod not running, or instant refresh off. It also catches a
  FrostMod too old to do it — re-applying the bike needs v0.9.9 or newer, and an older build
  takes the message, logs "unknown verb" and drops it, which from here looks exactly like
  success; that now reads "Update FrostMod to see model swaps live".
- **Installing a new version by hand no longer loops back to the "already installed"
  page.** MXB App sits in the tray after you close its window, so an installer you started
  yourself nearly always finds it running — and when the old uninstaller can't close it,
  the installer bounces you back to that page instead of installing. It now closes the app
  itself, WebView2 children and all, before anything is written or removed. The in-app
  updater was never affected, which is why this only turned up on a manual install.
  **Upgrading from 0.6.3 by hand?** That version's uninstaller predates the fix, so quit
  MXB App from the tray first (right-click the tray icon → Quit) — once you're on 0.7.0,
  it takes care of itself.
- **Updating FrostMod with MX Bikes open no longer fails** with "the process cannot access
  the file… (os error 32)". Windows won't let a loaded `frostmod.dll` be overwritten, so no
  amount of retrying could outlast a running game. The old binaries are renamed aside
  instead and the new ones take their place, so the update lands with the game still up —
  and the toast says to restart MX Bikes if the old FrostMod is the one still loaded.
- **A half-applied FrostMod update can't strand you on a version you never installed.**
  Both binaries now stage together and move into place as one unit, so a failure puts the
  previous install back and the version is recorded only once both files are really on
  disk. An install already carrying the wrong version number is caught by checksum rather
  than assumed fine, and repaired on next launch — or on demand with **Repair install**.
- **Browse gets past mxb-mods.com's bot protection.** When the site refuses the app, it now
  opens a small mxb-mods.com window, lets the Cloudflare check clear, and reuses the
  clearance afterwards — the same route already used to sign into the MX Bikes Shop.
  Headers alone couldn't fix this, which is why the same build worked on one connection and
  was refused on another. Honest caveat, as last release: the block isn't reproducible
  here, so it's verified by construction rather than by watching it cure the fault.
- **Browse knows what you already have.** The "Installed" badge almost never showed — one
  library scored 0 of 96 bikes, every one of them installed. It counted packed `.pkz` files
  only, missing extracted tracks and every paint, and compared post titles as exact
  strings, which they never survive. It now reads the full Library scan and matches titles
  the way a person would. (#26)
- **Downloads that Google Drive refuses now say why.** Download limit, private file and
  deleted file each come through with what happened and what to do — for a quota block,
  copy the file to your own Drive or wait a day — instead of blaming the page and sending
  you to download it manually into the same wall.
- **Presets works when your mods folder lives somewhere else.** `mxbikes.ini` can move the
  mods folder, but the game still writes profiles to `Documents`, so Presets came up blank.
  It now falls back there, and Settings shows the path it actually resolved to. (#27)
- **The empty Presets tab explains itself** — the folder it read, whether that folder
  exists, the likely cause, and a button straight to the Settings picker.
- **A slot can be cleared back to stock.** Every slot dropdown now leads with a "Stock
  (none)" row. Before, picking `full` for Protection could only be undone in the game's own
  UI or by hand-editing `profile.ini`. (#28)

### Changed
- **Library thumbnails show a bike's manufacturer logo** instead of a coloured sliver — its
  `logo.tga` was losing a tie to `team.tga`, a 32x64 strip. A real preview image still wins
  where a mod ships one, and cached thumbnails are rebuilt.
- **Hovering a name in the Library shows the full name, folder and location** — the row
  truncates hard, and the folder id is what you need to match a paint to its bike.
- **Translations can't silently go missing.** Each locale is typed against English, so a
  missing or invented key is a compile error rather than a runtime blank, and plurals go
  through `Intl.PluralRules` — French treats 0 as singular, and now so do we.

## 2026-08-06 — v0.6.3 — model swaps stop breaking bikes, Linux builds

### Added
- **Releases now say which file to download.** The release body led with "See the assets
  below", which was thin with three files and no help at all now there are six across
  three platforms. It opens with the Windows `.exe` — what nearly everyone here needs —
  and tucks macOS and Linux behind a fold, noting that the `.sig`/`.tar.gz` files are the
  updater's and shouldn't be downloaded. The Discord announcement labels the Windows link
  "start here" and gained a Linux (AppImage) link. Both describe files by extension, so
  the rename step can't make them wrong.
- **Linux builds.** Releases now produce an AppImage, a `.deb` and an `.rpm` alongside the
  Windows and macOS installers, built on a third CI leg. The AppImage isn't optional —
  it's the only Linux artifact the updater can use, so `latest.json` gets its
  `linux-x86_64` entry from it. Pinned to Ubuntu 22.04 rather than `latest`, because an
  AppImage inherits its builder's glibc as a floor and would otherwise refuse to start on
  older distros.
- **MX Bikes is found automatically under Proton.** The game runs as a Windows process
  there, so it writes into the Wine prefix —
  `steamapps/compatdata/655500/pfx/drive_c/users/steamuser/Documents/PiBoSo/MX Bikes` —
  and never touches the real `~/Documents`. Detection checks the prefix first, and now
  also finds Steam installed via Flatpak or snap, or at `~/.steam/root`.

### Fixed
- **A failed install is no longer a dead end once you've browsed away.** The failure
  toast only offered Retry, and the error itself — the message, the destination picker,
  the reinstall controls — lives on the mod's own page. Leave that page while the
  download is running and the failure had nowhere to send you back to. The banner is now
  the way back: clicking it reopens that mod's detail page, restoring the mod type the
  install targeted so Browse and the detail page agree on folders and livery routing.
  Retry and the dismiss X still do only their own job. Shop installs, which have no
  browse page, keep the plain toast.
- **Swapping a bike's model no longer takes the bike with it.** The swapper treated every
  loose file in `mods/bikes/<Bike>/` as part of the model, so a swap carted the bike's own
  setup — the `.hrc` files naming each part's mesh, plus `.cfg` and `.geom` — off into
  `FrostMod Models/`. The game then couldn't see the bike at all, which is why a swapped
  model "didn't show in game" and then the bike itself vanished from the list. A swap now
  moves only the files a swap actually provides:
  - Each parked set records what it owns in `_files.txt` on the way in, so the reverse
    swap moves back exactly what it moved out instead of guessing.
  - Before any manifest exists, the set is scoped to the meshes at the bike root plus
    whatever that bike's other swap folders contain — self-scoping, and it leaves setup
    files the swaps never mention exactly where the game expects them.
  - A swap that legitimately ships its own `.hrc` still displaces the bike's, and still
    gives it back when you swap away.
- **Bikes already broken by this can be repaired in one click.** The Locker now spots a
  bike with no `.hrc` at its root — nothing left to tell the game which mesh each part
  uses — and offers to put the missing files back from the swap folder holding them. It
  copies rather than moves, so repairing can't break the swap set they came from, and a
  bike stripped bare (what swapping to an empty "no model" variant used to do) gets its
  whole set back and its active marker corrected, rather than setup with no model. Bikes
  that carry a packed `.pkz` inside their folder are left alone — a missing `.hrc` is
  normal there, since the loose files only layer over the packed bike.
- **Bikes and swaps whose mesh isn't called `model.edf` are visible again.** A bike may
  split its mesh one `.edf` per part (`96cr250.edf`, `96cr250_st.edf`, …); the viewer
  learned that in 0.5.2 but the swapper never did, so those bikes never appeared in the
  Locker, their swap folders were never offered for registration, and applying one failed
  with "missing its model.edf". Both sides now share one definition of a bike's files
  (`bikefiles`) and accept any `.edf` as a mesh.
- **Model swaps show up in Presets.** The scan keys on the bike's folder name while the
  Presets slot asked by the `bikeid` in `profile.ini`; the two agree in case only by
  convention, and any divergence silently produced an empty dropdown. The lookup is now
  case-insensitive, for bike paints as well. Incomplete sets (files but no mesh) are no
  longer offered, since applying one could only fail.
- **Browse survives mxb-mods.com's bot protection better, and says something useful when
  it doesn't.** A user hit `403 Forbidden` on every browse and got the raw reqwest text,
  percent-encoded URL and all. The client claimed to be Chrome while sending none of
  Chrome's headers — no `Accept-Encoding` at all, since reqwest's `gzip`/`brotli` features
  weren't enabled — kept no cookies, and was rebuilt from scratch on every call.
  - One client for the session, with a cookie jar so a `cf_clearance` is replayed rather
    than arriving cold, and connection reuse so typing in the search box costs one TLS
    handshake instead of one per keystroke — the traffic shape that invites rate limiting.
  - The header set Chrome actually sends, a full four-part Chrome version (no browser
    emits the `Chrome/126.0` form we were using), and gzip/brotli enabled.
  - 403 / 429 / 503 retry with backoff instead of failing on the first refusal, and each
    maps to a plain-English message with something to do about it.
  - A Cloudflare interstitial served as a 200 no longer reads as "No download link was
    found on this page" — it says the page was intercepted.

  Honest caveat: the 403 is not reproducible from here (the current client gets 200s), so
  this is a set of well-founded improvements rather than a confirmed cure. The clearer
  error means the next report will say which of these it is.
- **Folder lookups no longer depend on how a name is capitalised.** Windows and macOS
  don't care, so hardcoded lowercase `mods` / `profiles` always resolved. Under Proton the
  filesystem is case-sensitive, and a folder the game or a mod archive created as `Mods`
  was simply invisible. Resolution now falls back to a case-insensitive match, in the one
  helper every `mods/...` path already goes through.

### Changed
- **The Locker says what to do when it finds nothing**, instead of only what's missing —
  the two conditions a swap needs, and a Scan button — and the empty "Model swap" slot in
  Presets now explains that swaps are registered in the Locker and links there.
- **New swaps get noticed.** The startup prompt to file loose swap folders used to show
  once ever; it now tracks which folders it has asked about, so a swap installed later
  still gets offered. The Locker and Presets also re-scan when the mods folder changes,
  rather than waiting for a manual Refresh.
- **Windows-only features are hidden rather than offered and broken on Linux.** The
  FrostMod section — a Win32 DLL injected into the game — no longer appears, and can't be
  asked to download two `.exe`/`.dll` files that would never run. Instant preset refresh
  explains why it's unavailable instead of saying "Windows only" to a Windows user. The
  setup screen shows the Proton path rather than `Documents\PiBoSo\MX Bikes`. The frontend
  now asks the backend which OS it's on, instead of inferring it from `navigator.userAgent`
  (which can spot a Mac and nothing else).
- **Closing the window on Linux really closes it.** Close-to-tray relies on the tray
  surviving, but Tauri doesn't receive tray clicks through libayatana-appindicator and a
  stock GNOME desktop has no tray at all — hiding there could strand the window with no
  way back.

## 2026-08-06 — v0.6.2 — mod-manager performance, Discord release announcements

### Added
- **Every tagged release now announces itself in Discord.** A new `notify` job runs after
  the installers are renamed and posts one embed to the server's release channel: the
  version and its headline, the changelog section for that version (continuation lines
  folded back onto their bullets, since the file hard-wraps mid-sentence and Discord
  renders those breaks literally), and direct Windows / macOS download links pointing at
  the finished assets. The logic lives in `scripts/notify-discord.sh` rather than inline
  YAML so it can be run locally against a published release — `--print` dumps the payload
  without sending — before it ever fires in CI.
  - Gated to `Frostn1/mxb-app` on a real `v*` tag, so forks stay silent and
    `workflow_dispatch` test builds don't reach the channel.
  - The webhook is a credential and lives in the `DISCORD_WEBHOOK_URL` Actions secret,
    never in the repo. If it's missing the job warns and passes rather than failing a
    release that already built and published fine.
- **`Join the Discord` in Settings → About & updates**, opening the community invite in
  the system browser. The invite is permanent — a link that expires would leave a dead
  button in every already-shipped build.

### Fixed
- **A large library no longer locks the machine up on first open, or after changing the
  MX Bikes folder.** Two people hit the same wall from different directions — one on the
  very first launch with a big collection, one every time they repointed the folder.
  Both are the same storm:
  - The Library renders a card per installed mod and every card asked for its metadata
    the moment it mounted. Each request opens the `.pkz`, reads its descriptor, and
    decodes the preview image to a full-size bitmap before shrinking it to a 192px
    thumbnail — so a few hundred mods meant a few hundred simultaneous archive reads and
    image decodes competing for the same disk and RAM. Cards now request metadata only
    once they scroll into view, a few at a time.
  - The backend now gates archive inspection to 2–4 at once no matter how many callers
    arrive, and caps what a single preview decode may allocate. The gate is the real
    safety net: no UI change can reopen the floodgates.
  - Metadata cache entries were keyed on the mod's **absolute path**, so pointing the app
    at a moved or copied MX Bikes folder invalidated every entry at once and re-inspected
    the entire collection in one burst. They're now keyed on the file itself (name, size,
    mtime), which survives a move.
  - A freshly scanned library pulls everything already cached in a single round trip
    instead of one request per card, so a library that's been opened before paints
    without touching an archive at all.
- **`Change…` on the MX Bikes folder no longer blocks the window** — `set_mods_path` ran
  on the UI thread, where re-detecting the Steam install and restarting the watcher could
  stall it.
- **Scanning the tracks folder walks it once, not twice.** An extracted track's folder is
  the mod, so the scan now stops descending at it rather than walking its (often
  thousands of) interior files and comparing every path against every track found so far.

### Changed
- **The folder watcher waits for a copy to finish, and says what it picked up.** It used
  to pulse a reload on every debounced burst, so dropping a folder of tracks in asked the
  game to re-scan its content over and over *while the files were still being written* —
  a plausible cause of a track that only shows up after a full game restart. It now
  accumulates changes until the folder goes quiet (3s, capped at 45s) and fires one
  reload, skips half-written downloads (`.crdownload`, `.part`, `.tmp`), and collapses
  every change inside a mod to one entry so an extracting track counts once, not
  hundreds of times. The toast names what landed.
  - Scoping the reload to just the new mods stays FrostMod's call — its reload already
    rebuilds the content lists surgically, one list per frame. All this side owes it is
    a single pulse, once the writes are done.
- **The folder-watcher toast no longer claims more than it knows.** Signalling FrostMod
  only tells us its reload event exists and was poked; FrostMod can still abort (offsets
  mismatch on an unrecognised game build) or drop the request as re-entrant. The toast
  now says the mods were *added* and that a reload was *asked for*, rather than
  announcing that the game refreshed.

## 2026-08-06 — v0.6.1 — Rider tab gear slots

### Fixed
- **Rider tab: Kit / suit, Gloves and Boot paint no longer come up empty.** Three
  separate causes, all of which left slots blank or inert in the Rider studio while
  Presets looked fine:
  - Kit / suit, gloves and profile goggles are all looked up by **rider profile**.
    Presets gets one for free when it captures the live loadout; the Rider tab started
    from an empty loadout, so every profile-keyed slot resolved to nothing. It now seeds
    the first installed rider profile on load (a preset opened via *View in Rider* still
    wins).
  - Picking a glove or kit paint changed nothing in the 3D preview, because
    `load_rider_paint` bailed outright when no profile was set. It now falls back to the
    stock `default_mx` profile, matching what the body mesh already did.
  - A loose `.pnt` dropped straight into `mods/rider/boots` (or `helmets` / `protection`)
    belongs to no model folder, and the scan silently discarded every parentless paint.
    Those now land in a shared bucket that's offered for every model of that type.
- Slot options are unchanged for Presets other than picking up the same
  previously-discarded parentless paints.

## 2026-08-06 — v0.6.0 — garage bike-switch groundwork, CI gating, first-run setup fixes

### Added
- **Garage bike-switch — cross-platform groundwork.** First slice of letting a player
  swap their whole bike mid-session (offline, restricted to the race's class) without
  relogging or an admin restart:
  - New `bikeswap` module reads a bike's id / display name / **class** (`[data] cat`)
    from its `.ini`/`.cfg` (reusing the existing `cfg` parser), with class-matching that
    mirrors the dedicated-server `[event] category` semantics (empty = Open,
    `/`-separated list) and an installed-bike scanner. Unit-tested.
  - New FrostMod **command channel**: `signal_swap_bike` writes a `frostmod_cmd.json`
    command file and pulses a dedicated `Local\FrostModCommand` event (the reload event
    is left untouched). Tauri commands `garage_scan_bikes` / `garage_swap_bike`.
  - Pairs with FrostMod **Stage A** (observation-only) in the sibling repo, which logs
    the game's bike-load calls to confirm the loader offset before any live swap.
  - Online swapping is intentionally **out of scope** — the server is authoritative on
    what a joined client may change; this is offline/local only.
- **CI verification on every push and PR** (`.github/workflows/ci.yml`) — nothing checked
  a change before it landed: `release.yml` only runs on a version tag and `pages.yml` only
  deploys the site. Two jobs now run on pushes to `main` and on every PR: frontend
  (`npm ci` → typecheck → lint → build) and Rust (`cargo test --locked`) on both Linux and
  Windows, since Windows is what ships. Tests needing a real MX Bikes asset stay
  `#[ignore]`d. Verified the sidecar-less public variant — what CI actually builds —
  compiles and passes (108 tests). No `cargo fmt --check` gate yet: the tree has never
  been rustfmt'd, so that wants its own dedicated commit.

### Changed
- **ESLint actually runs clean now** — the config reported 85 errors, 72 of them
  `react/no-unknown-property` firing on react-three-fiber's three.js JSX in
  `ModelViewer.tsx` (typed by `@react-three/fiber`, so `tsc` is the real check) and one
  from a rule that was never registered. Added `eslint-plugin-react-hooks`
  (`rules-of-hooks` as an error, `exhaustive-deps` as a warning — v7's `recommended` also
  pulls in the React Compiler ruleset, which flags ~50 pre-existing patterns and deserves
  its own pass), pointed the Node-globals override at `.mjs` scripts too, and ignored
  Vite's gitignored timestamped config copies. Now 0 errors / 3 dependency-array
  warnings, so lint can gate CI.

- **Riders are identified by their MX Bikes GUID**, not just their rider name. A name is
  free text you can change between sessions and two people can pick the same one; a GUID is
  stable per install, and the dedicated server writes it next to the name on every
  connection. The agent reads the server's own log to know who is actually connected —
  which turns out to be a far easier route to a live roster than decoding the live-timing
  UDP feed, since the game's plugin API exposes no GUID for anyone but yourself. Claiming a
  GUID is first-come, so nobody can assert someone else's identity and have their paints
  served under it. Rider-name matching stays as the fallback until a GUID is supplied.

### Security
- **Bump swiper to 14.0.7** — clears a critical prototype-pollution advisory covering
  6.5.1–12.1.1. Unlike the vite/rollup/esbuild advisories (build-time only), this one
  ships: swiper drives the mod-detail image gallery. Major bump, but the API the gallery
  uses (`modules`, `navigation`, `pagination`, `onSwiper`, `onSlideChange`, `slideTo`)
  and the `swiper-button-*` / `swiper-pagination-bullet*` class names our CSS targets are
  unchanged; no React peer-dependency constraint. Remaining audit findings are all
  build-time tooling and don't reach the shipped bundle.

### Fixed
- **First-run setup no longer replays on every launch.** Two pieces of first-run state
  were stored in places that don't reliably survive a restart, and losing either one
  put the user back at the start:
  - *The setup screen.* `is_configured` was a bare "does `config.json` exist?" check, so
    anything that took the file out — an app-data wipe, a config written under a
    different Windows account, a half-written file, a failed save — dropped the user back
    into setup with no way out but redoing it. Since that screen's default action only
    runs auto-detection anyway, startup now re-detects instead: `config::load_or_detect`
    rebuilds the config from `Documents\PiBoSo\MX Bikes` when it's recognizably an MX
    Bikes folder (has `profiles/` or `mods/`), and setup appears only when that finds
    nothing. A corrupt `config.json` is now a parse *error* that triggers the same
    rebuild, rather than deserializing to an empty config that left the app pointed at
    no folder at all. Startup logs the config path and whether it was found.
  - *The intro slideshow and guided tour.* Both were gated on `localStorage` alone, which
    the webview drops whenever its storage is cleared. They're now recorded in the config
    (`welcomeSeen` / `tourDone`), with the old keys still honored and migrated on first
    launch so nobody sees the intro twice.
- **Changing the MX Bikes folder in Settings no longer resets everything else.** Both
  "choose a different folder" and "re-detect" called `createConfig` with just the path,
  and every field the frontend omitted was refilled from `AppConfig::default()` — so
  picking a new folder also wiped the detected game install and reset launch-at-startup,
  run-in-background, auto-run FrostMod, instant refresh and the mods watcher. They now
  call a `set_mods_path` command that touches only the folder (and restarts the watcher),
  matching how `set_game_path` and the other setting commands already behaved.
- **Seven unescaped apostrophes** in the viewer's empty/error copy (`ViewerDialog.tsx`).
- **Bikes that ship one mesh per part now load in the 3D viewer** — the viewer assumed
  every bike packs all four parts into a single `model.edf`, so a mod naming its meshes
  after the bike (e.g. `MX1OEM_1996_Honda_CR250`: `96cr250.edf`, `96cr250_fs.edf`,
  `96cr250_rs.edf`, `96cr250_st.edf`) failed outright with `no model.edf for bike folder`.
  Each part's mesh is now resolved the way the game does it — through its `.hrc`'s
  `level0 { scene = … }` — and every referenced mesh is parsed and merged. Textures are
  bound per mesh file, since a submesh's material index selects from its own file's
  texture pool. Bikes sharing one `model.edf` are unaffected (verified byte-identical
  output on the stock 2023 KTM 450 SX-F).

## 2026-08-04 — docs/site copy corrections

### Fixed
- **Supported mod types** — the site FAQ, feature list, meta description and README said
  tracks only; tracks, bikes and rider gear are all first-class today (`MOD_TYPES` in
  `src/api/mods.ts`), so the copy now says so and stops naming `mods/tracks` as the single
  install target.
- **MEGA downloads** — the site and README claimed MEGA isn't automated. It is: MEGA links
  are fetched and decrypted in-app (`download_mega` in `src-tauri/src/install.rs`). Only
  MEGA *folder* links still need a manual grab, which the copy now states precisely.
- **`.rar` archives** — both the site FAQ and README said `.rar` isn't supported. It is
  (`extract_rar` via the `unrar` crate); `.pnt` files are placed as-is alongside `.pkz`.
- **Installer formats** — the site download card and README offered an `.msi`. The bundle
  targets are `nsis`/`app`/`dmg`, so Windows ships an `.exe` only.
- **Release flow** — the README (and the workflow's own header comment) said releases are
  drafted for manual publishing; `release.yml` sets `releaseDraft: false` and publishes.
- **Stale roadmap** — rider gear/liveries and self-update are both shipped, so they moved
  out of "coming next"; the download section now says the app updates itself, and the
  tech-stack list names three.js / React Three Fiber behind the 3D previews.

## 2026-08-04 — v0.5.1 — repository housekeeping

### Changed
- **Patch version bump to 0.5.1** across `package.json`, `src-tauri/Cargo.toml` and
  `src-tauri/tauri.conf.json` (plus both lockfiles). No app or runtime behaviour changes
  since v0.5.0 — this release exists to tag a clean tree after the branch cleanup below.

### Removed
- **Stale branch cleanup** — deleted 13 local branches whose work is already in `main`
  (including the `backup/pre-email-rewrite` history backup and the superseded duplicate of
  the v0.5.0 commit), and the 7 matching branches on `origin`. `feature/garage-bike-switch`
  is deliberately kept: it holds unmerged bike-switch groundwork.

## 2026-08-04 — v0.5.0 — mods-folder auto-reload, live locker swaps, showcase site

### Added
- **Auto-reload on folder changes** — a debounced watcher on `<modsPath>/mods` signals
  FrostMod to reload the game when tracks or bikes are added outside MXB App (e.g. a manual
  download dropped into the folder). Toggleable in Settings → FrostMod, on by default. Only
  the content folder is watched — never `profiles/` — so gameplay churn (replays, telemetry)
  never triggers a reload.
- **Public showcase website** — a single-page GitHub Pages landing site (`site/`) for
  prospective users: hero, feature grid, how-it-works, download CTAs, and FAQ, styled with
  the app's frost/dark brand and a hand-built UI mockup (no external assets). Deployed by a
  new `.github/workflows/pages.yml` workflow on pushes that touch `site/**`. Repo-meta only —
  no app/runtime changes.
- **Gesture hint in the 3D viewer** — a muted legend in the canvas corner (rotate / zoom /
  pan) so it's obvious the preview is draggable. Hidden while a model or paint is loading.
- **Locked archives show their real name & preview** — on builds with the optional
  decoder module, a creator-locked `.pkz` (e.g. a locked track) now surfaces its name,
  author, length and thumbnail in the library instead of an anonymous "Locked" entry. It
  stays flagged as locked (the files remain sealed — no unpack or 3D preview), and public
  builds without the module are unchanged.

### Fixed
- **Paint picker no longer sits under the close button** — the 3D preview's close button now
  sits inside the header row, vertically centred with the Paint/Goggles dropdowns instead of
  overlapping them.
- **First-run tour no longer runs behind the welcome slides** — the guided tour now starts
  only after the intro slideshow is dismissed, so its spotlights land on visible UI instead
  of hidden elements (previously it ran under the overlay and appeared to show nothing). The
  slideshow was also trimmed to just the intro; the per-feature walkthrough it used to
  duplicate is left to the tour.
- **Locker swaps now refresh live in-game** — switching a bike's model or sound in the
  Locker re-runs the game's look loader instantly (the same `instant_refresh` path presets
  already used), so the swap shows up without reselecting your profile. The swap toast now
  reports the refresh result. `apply_model_swap`/`apply_sound_swap` return a
  `SwapApplyOutcome`, and the refresh step is shared with `presets_apply`.

- **Riders are identified by their MX Bikes GUID**, not just their rider name. A name is
  free text you can change between sessions and two people can pick the same one; a GUID is
  stable per install, and the dedicated server writes it next to the name on every
  connection. The agent reads the server's own log to know who is actually connected —
  which turns out to be a far easier route to a live roster than decoding the live-timing
  UDP feed, since the game's plugin API exposes no GUID for anyone but yourself. Claiming a
  GUID is first-come, so nobody can assert someone else's identity and have their paints
  served under it. Rider-name matching stays as the fallback until a GUID is supplied.

### Security
- **Bump postcss to 8.5.25** — pins the transitive `postcss` (pulled in by Vite) via an npm
  `overrides` entry, clearing two GHSA advisories for path traversal / arbitrary `.map` file
  disclosure through attacker-controlled `sourceMappingURL` in CSS comments. Build-time only;
  the shipped app is unaffected. (Landed after v0.4.0 was published.)

## 2026-08-04 — v0.4.0 — onboarding tour, editable presets, decoder-aware previews

### Added
- **First-run guided tour** — an interactive spotlight walkthrough that runs once on
  first launch (after Setup), highlighting the Browse, Library, Locker, Presets, Rider,
  FrostMod status, and Settings areas with anchored coach-mark bubbles and driving the
  navigation as it goes. Layered on top of the existing Welcome carousel (reused, not
  replaced), gated on a `mxb:tourDone:v1` flag so it shows once for everyone, and
  replayable anytime via a "Replay tour" button in Settings → About.
- **Per-screen help hints** — a small `?` icon beside each screen's title (Browse,
  Library, Locker, Presets, Rider, Settings) opens a popover explaining what the screen
  does. Reuses the existing popover component. The redundant inline header subtitles on
  Locker, Presets, and Rider were removed now that the same copy lives in the hint.
- **Edit saved presets after creation** — each saved preset has an Edit action that
  loads it into the builder in an explicit "editing" mode; you can rename it or change
  any slot, and saving asks for confirmation (spelling out an update, a rename, or a
  replace) before writing.

### Changed
- **Setup surfaces the MX Bikes install path** — first-run onboarding now actively
  scans for your Steam MX Bikes install (the folder with `rider.pkz`, powering the 3D
  rider preview) and shows the detected path with a "Found" badge, or a manual folder
  picker when it can't be found. The chosen/confirmed path is saved on completion. The
  path was already auto-detected silently; this makes it visible and correctable during
  install.
- **Game install path auto-detected on launch** — if the MX Bikes install folder was
  never set (e.g. the game was installed after first setup), it's now detected and saved
  on startup, so the 3D rider preview works without a manual pick.
- **Rider preview shows a loading state** — while the rider model resolves for the first
  time, the preview shows "Loading rider…" instead of a placeholder body.
- **Bike 3D preview requires the optional decoder module** — builds compiled without the
  optional local module now hide the bike 3D preview entirely instead of showing an empty
  one; official release builds include the module. Rider/gear previews are unaffected.
- **UI cleanup** — the Shop tab is hidden for now, the app title moved into the sidebar
  header (above Browse), Settings moved to the bottom of the sidebar, and the title bar
  logo was removed.

## 2026-07-29 — v0.3.2 — presets: tolerate non-UTF-8 profile.ini

### Fixed
- **Presets tab no longer errors on non-UTF-8 `profile.ini`** — MX Bikes writes profiles in
  Windows-1252/Latin-1, which isn't always valid UTF-8, so reading them failed with
  "stream did not contain valid UTF-8". Profiles are now decoded tolerantly (UTF-8 with a
  Latin-1 fallback), and applying a preset re-encodes in the original encoding so accented
  names round-trip byte-for-byte and the `.bak` stays identical to the original.

## 2026-07-22 — v0.3.1 — folder downloads, library multi-select, full-height fix

### Added
- **Library multi-select** — a new **Select** mode turns cards into checkboxes so you can
  act on many mods at once: **Uninstall** (each to the Recycle Bin), **Move to folder**
  (packaged `.pkz` items), and **Select all / none**. Reuses the existing per-item move/
  uninstall commands.

### Fixed
- **Google Drive folder links** now resolve to the mod's `.pkz` inside the folder instead
  of failing with "Google Drive returned an unexpected page". The folder listing is scraped
  and the archive is picked, skipping bundled server/source sub-folders.
- **Installs place only the `.pkz`** — when a downloaded archive bundles the client `.pkz`
  alongside a dedicated-"server" build and the unpacked track source, only the `.pkz` is
  installed; the extras no longer get dumped into the game folder. Applies to every host
  (Google Drive, MediaFire, MEGA).
- **Download origin is now accurate** — the shown mirror (Google Drive / MediaFire / MEGA /
  …) is derived from the actual link, not from an author-typed label that could read as
  something unrelated (e.g. "GoWithTheFlow").
- **Toast banners are dismissible** — added a close (✕) button and swipe-to-dismiss, so a
  persistent failed-install banner can be cleared.
- **Full app height on macOS** — the sidebar and content now fill the whole window even
  when a view's content is short. WKWebView doesn't resolve `height: 100%` against a `1fr`
  grid row, which collapsed the layout to content height; the outer shell is now a flexbox
  column.

## 2026-07-19 — v0.3.0 — sound swaps, auto-register loose sets, update banner

### Added
- **Sound swaps (sound mods)** — the Locker now manages each bike's engine sound the
  same way it manages models. A sound set (`engine.scl` + `sfx.cfg`, plus any `.wav`/
  `.mp3`) is swapped between the active loose files at the bike root and variants parked
  in `<Bike>/FrostMod Sounds/<name>/`, with an always-present **Stock** entry to revert to
  the built-in sound. Model and sound swap **independently** — switching a model preserves
  the sound (a model swap no longer drags audio along). A sound can optionally be **tied**
  to a model swap (`_bindings.json`), so it travels with that model: activating the model
  pulls its sound in, and leaving reverts to Stock. New Tauri commands `scan_sound_swaps` /
  `apply_sound_swap` / `bind_sound` / `unbind_sound`. The sidebar item is renamed
  **Model Swaps → Locker**.
- **Auto-register loose model & sound sets** — on launch the app now scans each bike for
  model sets (a folder with a `model.edf`) **and** sound sets (a folder with `engine.scl` +
  `sfx.cfg`) dropped outside their library — either straight in the bike dir or in an
  ad-hoc container folder like `models/` or `sounds/`. If any are found it offers to
  **register** them: "Register & move" relocates each into the right library
  (`<Bike>/FrostMod Models/<name>/` for models, `<Bike>/FrostMod Sounds/<name>/` for
  sounds) so they appear in the Locker, while "Just create folders" only creates the
  library folder(s) and leaves the files put. The prompt shows once then snoozes; the
  Locker keeps a persistent banner to register later. New Tauri commands
  `detect_loose_swaps` / `register_loose_swaps`.
- **Update banner** — when a newer signed build is available, a slim dismissible bar now
  appears below the title bar (`MXB App vX.Y.Z is available`) with an "Update & restart"
  button that shows live download progress. It replaces the previous transient toast for
  the "update available" case. The app re-checks every 6 hours while it's open (not only at
  launch), and dismissing a version keeps it hidden until a newer one ships. Manual "Check
  for updates" in Settings still toasts "You're on the latest version" / errors.

## 2026-07-19 — v0.2.3

### Fixed
- **Empty model swaps are now selectable** — a model-swap variant with no files (an
  intentional "no model" set) is applicable instead of greyed out. Applying it backs the
  current model into the library and leaves the bike with no model; swapping back restores
  it. Sets that have files but are missing `model.edf` remain disabled as incomplete.

## 2026-07-19 — v0.2.2

### Added
- **Custom profiles folder** — Settings can now point at a `profiles` folder that lives
  outside your MX Bikes folder (the split-folder edge case), so preset creation works for
  those players. It defaults to `<MX Bikes folder>/profiles` and appears nested under the
  mods folder as an optional customization, with a "Reset to default".
- **Automatic Steam game-install detection** — the MX Bikes install (which holds
  `rider.pkz`) is now found automatically by scanning Steam libraries, incl. extra library
  drives via `libraryfolders.vdf`, so the 3D rider preview works out of the box. Added a
  "Detect automatically" action for the install folder, plus a runtime fallback so
  existing configs benefit without reconfiguring.

## 2026-07-19

### Fixed
- **Rider gear renders textured, never smeared or blank** — helmets, boots and
  protection now bind each submesh to its own paint:
  - A helmet whose selected paint is missing no longer renders solid white (the goggle
    lens was being smeared over the whole shell); the shell falls back to the model's
    first packed paint.
  - Gear with an unknown/stale paint name (e.g. a boot paint not packed in the model)
    now falls back to the model's first paint instead of rendering flat grey.
  - Stock / "free" gear (helmet, boots, protection) is now textured — the game-pkz
    fallback path was loading the mesh but never binding its paint.
  - An unbound submesh now renders neutral grey instead of borrowing another part's
    texture.
- **Rider gear load failures are now logged** — a chosen model/paint that fails to load
  is written to the app log (instead of silently vanishing), so client-side issues are
  diagnosable.

## 2026-07-18 — v0.2.1

### Fixed
- **Helmet sits better on the rider model** — slightly smaller helmet scale so it
  proportions correctly against the body.

## 2026-07-18 — v0.2.0 — per-part bike textures, rider gear preview, library 3D quick-view

Highlights of this release (full detail in the dated entries below):
- **Per-part bike textures in the 3D viewer** — each mesh part binds its own map
  (metals, plastics, number plate, exhaust) via the model's material index, instead
  of one texture smeared over the whole bike.
- **Rider gear preview** — helmets, boots and goggles (and their paints) now render
  on the rider model, including paints from extracted (loose-folder) gear.
- **Library 3D quick-view** — a one-click 3D preview button on library items.
- **Rider / Presets reorg** — presets no longer embed a 3D preview; preview a build
  from the Rider tab instead.

## 2026-07-18 — internal cleanup

### Changed
- Trimmed verbose source comments across the codebase, keeping only short notes
  that clarify non-obvious parameters, byte offsets and invariants.

## 2026-07-18 — rider gear paints from extracted folders + goggles

### Fixed
- **Extracted (loose-folder) gear now shows its paints instead of rendering grey.**
  The paint-name match only accepted `.pkz`-style internal paths (`/paints/…`), so a
  paint in an *extracted* gear folder (`paints/…`, no leading slash) was skipped.
- **Folder helmets now load their goggle paints.** The gear-folder reader only scanned
  `paints/`; it now also reads `goggles/`, and the loadout's goggle-paint choice is
  threaded through `load_gear` so the selected goggles render.

## 2026-07-18 — helmet/boot browse shows models only

### Fixed
- **Rider browse "Helmets" and "Boots" now list only models, not paints.** The chips
  pointed at the parent categories (Helmets 33 / Boots 31), which also aggregate
  paints, goggles and addons — so models and paints were mixed. They now query the
  dedicated model subcategories (Helmet Models 313 / Boot Models 343).

## 2026-07-18 — per-part bike textures, library 3D quick-view, Rider/Presets

### Added
- **Quick 3D-view button on library items.** A 3D-cube icon on each bike / gear /
  paint card opens the 3D viewer directly (shared eligibility logic with the detail
  view's "View in 3D").
- **Save a rider look by name in the Rider tab**, plus a **"View in Rider"** button in
  the Presets builder (and on saved cards) that opens the look on the player model.

### Changed
- **Bike parts now bind their real texture from the model's per-submesh material
  index** (the `.edf` `block-4` field), so each part gets its correct map — metals,
  plastics, number plate, exhaust — instead of the largest texture smeared over
  everything. Validated across Honda/KTM/Yamaha/Suzuki/TM. Number plates stay on the
  `gfx.cfg` override; a part whose index can't be resolved renders **neutral grey**
  rather than the wrong texture.
- **Presets no longer embeds a 3D preview** — preview a build via the Rider tab.
- **Refined rider boot seating on the player model** — larger boots, seated higher off
  the leg-bottom and nudged forward, with a wider outward stance so they sit naturally
  under the legs.

### Fixed
- **Heavy paints render again.** `.pnt` paint textures are downscaled to 1024² for the
  preview (they were shipped at full 4096²), so multi-map paints no longer blow the
  webview's WebGL memory budget and fail to show.

## 2026-07-18 — viewer: boots preview orientation & framing

### Fixed
- **Boots preview now renders correctly.** Four separate defects in the gear
  preview's boot handling:
  - *Upside down.* Boots share the gear frame but their worn-up axis is the
    **opposite** of the helmet's — after `to_right_handed` negates gear X, a boot's
    leg-opening sits at ≈-0.07 and its sole at ≈-0.50 (measured from the real Fox
    Instinct mesh), so "up" is +X, the reverse of the helmet's -X crown. Boots now
    take a dedicated `BOOT_ROT` (+90° roll) instead of the helmet's `GEAR_ROT` (-90°).
  - *Boots overlapping ("smooshed").* A boots `.edf` ships both feet as separate
    nodes (`boot_l`/`boot_r`) authored coincident at the ankle; they were rendered
    stacked. New `bootSides` splits them onto left/right feet (on-body), and the
    Library solo preview separates the pair by half a boot width.
  - *Toe-in splay.* Each foot now yaws so its heel→toe axis points straight forward
    (`straightenYaw`, from the front/back 20% of the mesh), cancelling the mould's
    built-in angle.
  - *Framing.* The solo boots pair is recentred on the origin explicitly (the
    up-righted bbox sits well below its own origin), so the camera frames it instead
    of leaving it under view.

## 2026-07-18 — viewer: un-mirror gear/rider

### Fixed
- **Rider gear/helmet artwork no longer renders mirrored.** MX Bikes is a DirectX
  (left-handed) engine; bikes were already converted to three.js' right-handed frame
  (`to_right_handed`) but gear/rider meshes deliberately were not — on the assumption
  a mirror is "invisible on a helmet shell." It isn't: decal text ("Red Bull",
  "Oakley", "Troy Lee Designs") read backwards on every gear part. Gear/rider now goes
  through `to_right_handed` too, and `GEAR_ROT` flips to a −90° roll to keep the helmet
  upright under the flipped up-axis (front-back and the left-right→−X mapping are
  unchanged, so the boot mirror and seating anchors still hold). Removed the now-unused
  `orient_windings_nodes`/`orient_windings` lighting-only path.

## 2026-07-17 — viewer: preview gear paints on the stock model

### Added
- **Loose gear paints (boots / helmet / protection) preview on the game's stock
  model** (`load_stock_gear_model`). A boot paint installs as a bare `.pnt` with no
  model — the boot *model* is stock, in `rider.pkz` — so previewing one now loads
  the stock boots mesh and applies the paint, the same way a rider-outfit paint
  renders on the stock body. Wired for the `bootPaint`/`helmetPaint`/`protectionPaint`
  Library categories; outfit/glove paints keep the rider-body preview.
- A caption notes when a paint is shown on the stock model, since a `.pnt` painted
  for a *different* model (its texture name won't match the stock one) is
  force-applied and may not line up — e.g. the installed `Purple White Alpinestar
  Boots.pnt` (texture `aboots`) and `RDS Leopard GBootz W.pnt` are for boot models
  not installed, so they render on the stock boots but with mismatched UVs. Stock
  boots + a stock-named paint line up perfectly.

### Fixed
- **Rider gear LODs no longer render stacked.** Gear packs its LODs as repeated node
  names in one `.edf` (the stock boots ship `boot_l`/`boot_r` three times);
  `keep_lod0` keeps only the highest-detail node of each name wherever rider-side
  meshes are decoded.

## 2026-07-17 — browse: separate boot/protection paints from models

### Added
- **Boot Paints and Protection Paints browse filters.** mxb-mods splits each gear
  type into a model category and a paints child (Boots 31 / Boot Paints 126,
  Protection 36 / Protection Paints 135) — the same split the site's search uses.
  The Rider tab already surfaced Helmet Paints; it now surfaces all three, so a
  paint can be found without wading through models.

### Changed
- **Gear paints install onto the right model kind.** When a paint comes from a
  known paints category (`riderPaintKind`), the install destination is biased to
  that kind's installed models only — a boot paint targets a boot model (and
  falls back to the sole installed boot model, the "just installed a new model"
  case), never a helmet/protection folder. The shared per-type remembered folder
  is also ignored when it belongs to a different gear kind.

### Added
- **Goggles are textured and paint-selectable.** A helmet's `.edf` carries a
  separate `goggles` submesh, and the mod ships a `goggles/` paint folder (its own
  texture, e.g. `TLDSE4goggle`) distinct from the shell's `paints/` (`TLDSE4`). The
  viewer now binds each submesh to its own paint and adds a **Goggles** dropdown
  next to the Paint one, so the lens/strap colour can be picked independently. Six
  goggle paints + fourteen helmet paints listed for the TLD SE4, verified.

### Fixed
- **Goggles wore the helmet skin.** Gear was drawn with one material per `.edf`
  node, so the goggles submesh sampled the helmet atlas at its own UVs and rendered
  dark/garbled. Gear now builds **per-submesh** materials (the path bikes already
  use), binding `goggles`→goggle texture and everything else→the shell texture. The
  binding is by submesh name, so it holds across mods without hard-coded texture
  names.

## 2026-07-17 — viewer: the model is left-handed (mirrored bike + inside-out lighting)

### Fixed
- **`.edf` models are authored left-handed (DirectX); three.js is right-handed**
  (`edf.rs::to_right_handed`, applied in `main.rs` after `assemble_bike`). Feeding
  those coordinates straight in mirrored the model, which caused two bugs that
  looked unrelated:
  - **Mirrored artwork** — "HONDA" on the seat and "CRF"/"450R" on the shrouds
    rendered back-to-front (the reported "seat is flipped").
  - **"Holes" / dark facets** — a mirror inverts triangle orientation, so against
    the model's own normals **100.0%** of the Honda's `chassis`/`fsusp` triangles
    read as back-facing. Backface culling was never involved (the viewer renders
    `DoubleSide`, so nothing ever vanished): `DoubleSide` lighting does
    `normal *= gl_FrontFacing ? 1 : -1`, so every normal was negated and the whole
    bike was lit from the inside. The geometry was complete the entire time.

  Negating X on positions + normals fixes both at once, and the winding then agrees
  with the normals with no re-winding. Applied *after* assembly deliberately — the
  `.geom` mounts and rake rotations are authored in the game's frame, and mirroring
  X inverts a rotation about X. Proven by software-rendering the real Honda: the
  text reads correctly and the black facets resolve into solid red bodywork.
- **Rider/gear lighting** (`edf.rs::orient_windings_nodes`). Gear shares the same
  left-handed convention (boots 100.0%, TLD SE4 helmet 99.9% back-facing) and was
  lit inside-out too, but it's authored X-up and the viewer bbox-fits it with
  anchors tuned to the un-converted frame — so its winding is corrected for
  lighting while its geometry is left alone.
- Confirmed **`flipY = false` is correct** and left unchanged. Both `.pnt` and
  embedded `model.edf` textures are stored bottom-row-first, and `flipY = true`
  drags the atlas's engine-metals region onto the bodywork. The mirrored text came
  from the mesh, not the texture.

### Added
- **Paints that don't fit the model are now labelled** instead of silently doing
  nothing (`BikePaint.appliesToModel`; dropdown shows "— not for this model" plus a
  note on the canvas). A `.pnt` replaces a model texture *by name*, which is the
  whole mechanism: the Honda binds `2021crf`/`w_plate`/`chain`, so its own
  `stock.pnt` (ships `chain`, `wheel`…) applies, while `#96_CR450F'26.2HRC_TRD.pnt`
  ships only `plastics`/`plastics_n` — it's painted for a '26 HRC model-swap body
  kit that isn't installed, binds nothing, and the game wouldn't apply it either.

## 2026-07-17 — viewer: `.edf` indices start at `ic+4` (the root of every mesh artifact)

### Fixed
- **`.edf` index buffers are read from `ic+4`, not `ic+8`** (`edf.rs`). There is no
  flag word after `tri_count`: the zero read there is `idx0`, which is 0 because
  every node's first triangle is `(0,1,2)`. The off-by-one validated itself —
  skipping `idx0` at the front and eating the trailing `submesh_count` at the back
  landed the name anchor exactly — so blocks "checked out" while every triangle was
  built from a shifted index window. This was the single root cause behind the
  shattered/faceted gear, the streaks, the holes and the half-rendered rider.
  Proof: the decode now yields exactly `tri_count` triangles with zero degenerates
  (stock helmet 4120/4120, TLD SE4 6318/6318, boots 1950, armour 2922), and the
  rider body renders as a clean, complete figure.

### Removed
- **The strip decoder, the degenerate-ratio heuristic and the UV-span streak
  filter** — all three existed only to compensate for the bad offset. There is no
  strip encoding in this format; bikes, gear and the rider body are all plain
  triangle lists. `parse_rider` is gone (callers use `parse`), and the UV-span rule
  is gone with it — it was deleting real geometry.

## 2026-07-16 — viewer: read the bike's configs instead of guessing

### Added
- **`gfx.cfg` + `.hrc` are now loaded** from a bike (`cfg.rs`). They ship as plain
  text inside the `.pkz` and state outright what the viewer used to infer: which
  node is a part's full-detail mesh, and which mesh group binds to which texture.
- **Every texture packed in a `model.edf` is extracted under the model's own name**
  (`2021crf`, `exhaust_22`, `w_plate`; `plastics`, `450f_metals` on the KTM) instead
  of keeping only the largest and renaming it `albedo`. Those names are the whole
  binding mechanism, and collapsing them threw them away.

### Changed
- **LOD selection is `.hrc`-driven.** A `.hrc` names `level0` and its LOD variants
  outright, so the old heuristic (strip a `b`/`c` before the first digit, tiebreak on
  triangle count — which once silently flipped the KTM 450 onto its un-placeable
  LOD-B chassis) is now only a fallback for a loose `.edf` with no configs.
- **Texture binding moved to Rust and is driven by the bike's files**, not by regex
  over mesh-group names in the viewer. `gfx.cfg`'s `texture = …` overrides win
  (`plate → w_plate`, `chain → chain`); everything else takes the model's primary
  diffuse; a paint replaces a model texture of the **same name**. The viewer now just
  looks the resolved name up.
- Bike textures use `RepeatWrapping` — the number plates' UV islands run outside
  0–1, and the Honda's exhaust is authored on UV tile 1.

### Fixed
- **Bike paints smeared across the whole bike** (rider number in the wrong place, the
  paint map dragged over the rear fender). The viewer forced *every* mesh group to
  the paint's `plastics`, so a paint authored for a different model was stretched
  over parts it was never drawn for — engine, forks, swingarm and all. A paint only
  applies where the model names a texture the paint carries; a stock Honda's body
  texture is `2021crf`, so its `'26 HRC` paints (drawn for a swapped model) correctly
  leave it alone now, rather than being smeared over it.
- **The exhaust wore body graphics.** The Honda's exhaust is authored wholly on UV
  tile 1 (u ∈ [1.001, 2.000]), which selects a second texture (`exhaust_22`) sampled
  at `u - 1`. Verified by rendering: it now reads as brushed metal.

## 2026-07-16 — v0.1.6

### Fixed
- **Gear mods rendered as shattered polygons**: a mesh's index buffer is either a
  stitched triangle *strip* or a plain triangle *list*, and content exports both —
  PiBoSo's own gear/rider are strips (~50% of their triples are degenerate
  stitches), while e.g. the `TLD SE4` helmet mod is a list (6%). Decoding a list as
  a strip invents ~3.7 triangles per vertex of garbage (a closed mesh is ~2), which
  is exactly the shattered surface and streaks. Each node now picks from its own
  degenerate ratio instead of being told by the caller.
- **Gear rendered lying on its face**: helmets/boots/protection are authored
  **X-up** (a helmet extends up from an origin at the neck), not Z-up like bikes or
  Y-up like the rider body — so they need a roll about Z, not the bike's X flip.
  Verified by rendering the mesh down each axis.
- **Gear previewed at a top-down angle**: the viewer's camera sits high to look over
  a bike; a single gear item is small and centred, so it now gets a level view.
  (The move also has to go through OrbitControls, which owns the camera and was
  silently reverting it.)
- **Packaged `.pkz` mods extracted as empty files**: an archive written *streaming*
  leaves its per-entry sizes zero in the local file header (they live only in the
  central directory), so every entry came out 0 bytes — a packaged gear mod looked
  like it simply had no model. Sizes are now read from the central directory, with
  the local header as fallback. Verified on a real 30 MB helmet mod (`helmet.edf`
  0 → 9.1 MB) with no change to OEM bike/track archives.
- **Installed gear mods never rendered**: the gear loader only looked for an
  *extracted folder*, but gear installs as a packaged `.pkz` — and the Library only
  passed bikes to the 3D viewer, so opening a helmet showed the rider body wearing
  that helmet's paint. Gear now loads from a folder **or** a `.pkz`, and a
  helmet/boots/protection item opens as a standalone 3D preview of that piece.
- **Paint colours were channel-swapped everywhere**: `.pnt` pixels are stored
  **RGBA**, but the decoder swapped them as if they were BGRA — turning every
  paint's navy into brown and red into blue, on bike liveries as well as rider
  kits. Proven against PiBoSo's own stock `white_navy.pnt`, whose navy only reads
  as navy unswapped. Pixels are now returned verbatim; added an `#[ignore]`
  real-file guard (`stock_white_navy_decodes_navy_not_brown`) so it can't regress.
  (The old `libpnt` fixture uses the opposite order to the real game files, so it's
  no longer treated as ground truth for channel order.)
- **Rider body rendered as a shredded half-mesh**: skinned models store their
  indices as stitched triangle **strips**, not lists — reading them as a list
  recovered only ~1/3 of the surface, wrongly grouped. New `edf::parse_rider`
  strip-decodes them (rider body: 2,840 → 11,701 triangles, a solid figure), while
  bikes/gear keep the list decode (`edf::parse`) their non-submesh parts need.
- **Rider paint mapped as noise**: the `.edf` UV block is a single 2-float set
  (**stride 8**), not two sets at stride 16 — the old read sampled every *other*
  vertex's UV. Per-triangle UV span dropped 0.44 → 0.053.
- **Paints were mapped upside-down**: MX Bikes is a DirectX game, so its textures
  use a **top-left UV origin**; three.js's default `flipY` mirrored them, making
  the torso sample the pants region ("the rotation is off"). Now `flipY = false`.
  Proven on stock `white_navy.pnt`: flipped it renders an asymmetric kit (one leg
  yellow, one navy), unflipped a correct symmetric one. Affects bike liveries too.
- **Streaky "lines" across the rider**: strip-transition triangles whose vertices
  straddle different UV islands smear the atlas across the model. They're often
  short in 3D, so the existing long-and-thin sliver test missed them; they're now
  dropped by a UV-span test (a real triangle covers ~0.03 of the sheet, these span
  0.85–1.0). Strip decode only, so bikes are untouched.
- **Rider preview was slow**: the body was re-read from the 105 MB `rider.pkz` and
  re-parsed (28 MB `.edf`) on every open; now cached per profile.

### Added
- **Full-bundle preset sharing ("they have nothing" import)**: a preset can now be
  shared as a complete asset bundle, not just a config code. **Create full bundle**
  in the Share dialog resolves every asset the loadout references (liveries, gear
  models + paints, gloves, outfit, tyres, model-swap variants) via `scan_library`,
  zips them into a `mods/`-mirrored tree plus `preset.json`, uploads it to an
  anonymous host (pixeldrain), and returns a share code with the download link
  embedded. **Full import** on the other end downloads the bundle (reusing the
  Google Drive / MediaFire / Mega / direct download + `place_mod` pipeline) and
  installs every file into the correct `mods/` subfolder — so a recipient who owns
  none of the mods still gets the complete look. New Rust modules `bundle.rs`
  (resolve/build/import) and `upload.rs`; `preset_bundle_stats` /
  `preset_bundle_create` / `preset_bundle_import` commands. Backward-compatible: an
  optional `bundle` field on `Preset`, so legacy `MXBP1-` codes still decode. The
  Share dialog previews bundle size + which slots can't travel and notes the link
  is public/temporary; free-text fonts and stock/uninstalled slots aren't bundled.
- **3D preview in Presets (bike + rider)**: a live 3D panel renders the current
  loadout — the real bike model decoded from its `.edf`/`.pkz`, its livery, and the
  rider's installed gear (helmet/boots/protection meshes + suit/gloves paints) — and
  updates as you change slots. Native decoders (`edf`, `paint`) mean no external
  tools. Optional **game install folder** setting (Settings → MX Bikes folder) points
  at the MX Bikes install so the real rider **body** (`rider.pkz`) can load.

### Changed
- Heavy backend commands (model/paint/library loads, `.pkz` decode) now run **off
  the UI thread** (`async` + `spawn_blocking`), so opening the viewer or library no
  longer freezes the window and a malformed asset returns an error instead of
  crashing.

### Fixed
- **More paints render in the 3D viewer**: some `.pnt` paints are packaged in a
  non-plain container rather than a plain `PNT\0` file. The paint decoder now
  handles both transparently (`paint::decode_any`), used everywhere paints are read.
- **Much faster 3D bike-model load**: textures encode with fast deflate and in
  parallel (`rayon`) instead of serial max-compression PNG — big bikes load quickly.
- **No more freezes / blank white screens**: added a global + canvas `ErrorBoundary`
  with a WebGL context-loss handler, so a render error shows a recoverable panel
  instead of an unrecoverable white screen.
- **Rider body no longer see-through**: rider meshes render double-sided
  (`THREE.DoubleSide`), so the body reads as solid.
- **Reliable `tauri dev` startup**: a `predev` step frees the Vite port, and dev
  builds fully quit on window close (release builds still hide to tray) so the port
  isn't orphaned.

## 2026-07-15 — v0.1.5

### Added
- **Instant preset refresh (Windows)**: applying a preset while MX Bikes is
  running now updates the bike's look **live** — no game restart and no manual
  profile reselect. It re-runs the game's own profile loader in place (found by
  reverse-engineering `mxbikes.exe`). **On by default**; toggle under
  **Settings → General → Instant preset refresh**.
- **Honest apply feedback**: the apply toast now says exactly how it took effect
  — refreshed live, "reselect your profile in-game to load it" (while the game is
  open), or "loads next launch" — instead of implying a FrostMod content reload
  already applied the new look.

### Changed
- Instant refresh lives in **Settings** (default on), not as a toggle inside the
  preset menu, so it doesn't alarm players mid-customization.
- `presets_apply` returns a richer `PresetApplyOutcome` (`content_reload`,
  `game_running`, `live_refresh`); new `gameproc` module handles game detection
  and the in-place loader call; new `instant_refresh` setting persists the choice.

### Fixed
- **FrostMod update no longer fails with "file in use"**: updating FrostMod from
  the app now **stops** the running FrostMod first, overwrites
  `frostmod.exe`/`.dll` (with a short lock-release retry), then **restarts** it —
  so updates are seamless instead of erroring because the files were in use.

## 2026-07-15 — v0.1.4

### Added
- **Sound mods visible in the Library**: installed bike sounds now appear as
  their own **Sound** entries. Because a sound merges into an OEM bike folder
  (indistinguishable from stock on disk), the app records provenance at install
  time (`soundmods` store → `sound-mods.json`) and the Library surfaces exactly
  those bike folders that still carry the sound files — no guessing, no
  mislabeling stock bikes. New `sound` library category (label/icon).
- **Auto-pick the right sound download per bike**: sound-mod pages list a
  *different* download per bike ("Just KTM 250SX-F") plus a "Main pack with all
  bikes" default — these are **not** mirrors. The install dialog now treats them
  as per-bike options, auto-selecting the link that matches the chosen bike (and
  falling back to the all-bikes pack), instead of claiming "all mirrors contain
  the same file". New `pickDownloadForBike` + `isSoundContext`/`SOUND_CATEGORY_ID`.
- **Presets — customization loadouts**: new Presets tab that saves a full look
  (bike livery, number/suit fonts, tyres, rider kit, helmet + paint, goggles,
  gloves, boots + paint, protection + paint, riding style, race number) and applies
  it to a bike on command. MX Bikes keeps the selected look **per bike** in
  `profiles/<profile>/profile.ini` (one section per slot, keyed by bikeid); a preset
  is a bike-agnostic bundle of those values. Capture a bike's current look or build
  one from installed mods (dependent pickers — helmet paints follow the chosen
  helmet, etc.), save it named, and quick-apply — writing only the target bike's
  rows (with a `profile.ini.bak` backup) and nudging a running FrostMod to reload.
  A preset can also carry a **model swap** (applied via the Locker's model-swap
  machinery). **Share** presets as portable `MXBP1-…` codes (copy/paste) that others
  **Import**, with a missing-mod warning for anything they haven't installed. New
  line-oriented profile.ini editor (`presets` Rust module) that rewrites only the
  targeted `<bikeid>=` lines, `presets_*` Tauri commands, and a `presets.json` store.
- **Model Swaps — in-app bike model swaps**: new Model Swaps tab that mirrors FrostMod's
  in-game model swapper (F8 > 3) from the app. Lists each swappable bike (a folder
  with a loose `model.edf` **or** a `FrostMod Models/` library — so a bike whose
  active Original is `.pkz`-packed still shows and stays reachable), its active
  model, and every alternate set under `<Bike>/FrostMod Models/`, and lets you
  switch between them — the same backup-current / move-in-chosen file dance (whole
  loose set, `paints/` left put, with rollback) and `_active.txt` marker FrostMod
  uses, so the two stay interchangeable. Signals a running FrostMod to live-reload
  after a swap. New `scan_model_swaps` / `apply_model_swap` Tauri commands (Rust
  `modelswap` module).
- **Silent FrostMod setup**: FrostMod now installs and starts automatically on
  first run instead of showing a "Set up FrostMod?" prompt. Added a manual
  re-check button next to the FrostMod row in Settings.
- **In-app MEGA downloads**: MEGA public file links now install directly in the
  app (fetch + decrypt via the pure-Rust `mega` crate on the existing reqwest
  client) with the same progress stages as other hosts — no browser round-trip
  and no external megatools/MEGAcmd binary required. Folder links still fall back
  to manual browser download.
- **In-app MediaFire downloads**: MediaFire file links install directly in the app
  again. Verified empirically (full 427 MB `.pkz`) that MediaFire's CDN no longer
  blocks the rustls client, so `resolve_mediafire` + the normal download path
  handle them — the old "CDN blocks non-browser TLS" workaround no longer applies.

### Changed
- **MX Bikes Shop installs route by mod type**: a purchased download no longer
  always lands in `mods/tracks`. A structured archive (a `mods/` tree, top-level
  `bikes/tracks/rider/…`, or a `<Bike>/paints/` livery bundle) now self-routes by
  its own folders — the livery-bundle case works regardless of the caller's
  default type — and content that can't be inspected (a locked `.pkz`) picks
  its bucket from the item's title (`guess_mod_type`) instead of assuming tracks.
- **FrostMod update check**: Settings now re-checks FrostMod against GitHub when
  it opens (and when the About "Check for updates" button is pressed), so a newer
  release surfaces an "Update to vX" button instead of a stale "Up to date".
- MEGA and MediaFire are no longer treated as "blocked" hosts in the install UI,
  so their mirrors get the in-app install button instead of the
  download-and-import fallback (`BLOCKED_HOST_PATTERNS` is now empty).

### Fixed
- **Sound mods no longer routed into a bike's `paints/`**: bike **sound** mods
  (`engine.scl` + `sfx.cfg`, plus audio samples) install to the bike-folder
  **root** (next to `paints/`), never inside it. The install picker now offers a
  per-bike **root** destination and defaults sounds to the name-matched bike; the
  Rust placer gained a sound-bundle guard that strips a stray `paints` segment so
  loose sound files can't be misfiled (with new placement tests). Well-packaged
  mods that carry a full `mods/bikes/…` tree already merged correctly — this also
  removes the misleading "install to paints" the dialog used to suggest.
- **FrostMod "up to date" false positive**: a failed or offline GitHub check no
  longer displays as "Up to date". The panel now distinguishes *Checking…*,
  *Couldn't check* (offering "Reinstall latest"), and a confirmed-current install,
  so users aren't told they're current when the check simply didn't run.
- **MediaFire link resolution**: replaced the stale `id="downloadButton"` fallback
  regex (which matched nothing on today's pages) with the current
  `aria-label="Download file"` link inside `#download_link`.
- **Bare `.pnt` paints install**: mods shipped as a loose `.pnt` file (not zipped)
  now pass through extraction like `.pkz` does, instead of failing with
  "Unsupported archive type". More common now that MEGA links install in-app.

## 2026-07-15 — v0.1.3

### Fixed
- **Kaizo servers no longer hidden from the browser**: the app now manages
  FrostMod's `frostmod_serverfilter.yaml` in the FrostMod folder. FrostMod's stock
  default filter blocked Kaizo (a `kaizo` name rule + a `k[a4][il1]z[o0]` spam
  regex); we now write a curated `# frostmod-filter v4` config that keeps the
  ad/cheat-shop spam rules but drops the Kaizo matches. Written on FrostMod
  install/update and refreshed before each managed launch, so existing installs
  get corrected automatically; a filter the user has hand-edited is left untouched.

### Removed
- **Locker (experimental 3D bike-livery viewer)**: removed the Locker scene and its
  sidebar/dashboard entries; the feature is dropped for this release.

## 2026-07-15 — testing feedback pass

### Added
- **Full library detail view**: clicking any installed track/bike/gear card opens
  a dedicated detail page — large preview (**click to enlarge in a lightbox**),
  all parsed metadata (name, author, length, altitude, location), format, size and
  on-disk path, plus quick actions (Move / Show in Explorer / Uninstall). Backed by
  a new `get_pkz_preview` command that returns a full-resolution preview (the card
  thumbnail stays small); `pkz` internals refactored into a shared `inspect` used
  by both.
- **Extracted-folder tracks now appear in the library**: tracks installed as loose
  files (not a single `.pkz`) are detected by their track markers (`.map`/`.trh`/…)
  and shown as one item with name/author/preview read from their loose `.ini` — the
  old scan only listed `.pkz` and silently dropped these.
- **Every rider category is now visible**: the Rider (player) library groups by
  category — Helmets, Helmet Paints, Goggles, Boots, Boot Paints, Protection,
  Gloves and Outfit/Kit — surfacing loose paints/gloves/goggles/outfit that the old
  `.pkz`-only scan hid (only helmets/boots showed before). Each item carries its
  info/thumbnail where readable.
- **Bike detail shows its liveries + model swaps**: a bike's detail view lists the
  paints in `<Bike>/paints` and any model-swap `.pkz` inside the bike's folder;
  gear models likewise list their paints/goggles. Backed by a richer
  `scan_library` command (kind/category/parent per item) used by the library while
  install pickers keep the leaner `get_installed_mods`.

### Fixed
- **New bikes no longer install into a bike's `paints` folder**: only actual bike
  **liveries** (WP category 37) default/route into `<Bike>/paints`; new bikes,
  sounds and unknown bike content default to `mods/bikes` root, and a remembered
  livery `paints` folder is no longer inherited by a subsequent new-bike install.
- **Install dialog no longer clips its own header/X**: the dialog is capped at
  `85vh` with a scrolling body, so expanding the folder picker can’t push the modal
  past the viewport and hide the close button.
- **Guard against accidental reinstalls**: quick-install, bulk-install and "Add to
  Library" now show an "are you sure — this overwrites the installed files" confirm
  when the mod is already in your library.

### Changed
- **Removed the retired "Wheels" bike browse category** (id 95) — it no longer
  maps to real content.
- **Uninstall works on extracted-folder mods**, not just `.pkz` files (moves the
  whole folder to the Recycle Bin).

## 2026-07-15

### Changed
- **v0.1.2 release** — bumped version across `package.json`, `tauri.conf.json`
  and `Cargo.{toml,lock}`.
- **About credits trimmed** to a single "Frost" credit (links to
  github.com/Frostn1); removed the Blarne / "Long live MXBMM" lines.
- **All app state now lives in one Local AppData folder**: config, shop session,
  and the FrostMod install moved from Roaming to
  `%LOCALAPPDATA%\com.frost.mxbikes\` (joining the existing cache), so everything
  is in one per-machine place. No migration (pre-release) — old Roaming files are
  simply re-created on next launch.

### Added
- **Rider content**: a new **Rider** browse section (Rider Kit, Helmets, Helmet
  Paints, Gloves, Boots, Protection) installing into `mods/rider`. Paints route to
  the right place automatically — helmet/boot/protection paints into their model's
  `paints`/`goggles` (pick the installed model, name-matched like bike liveries),
  and rider outfit + gloves into the rider **profile** you choose
  (`riders/<profile>/{paints,gloves}`, scanned from your install via a new
  `scan_rider_targets` command).
- **File logging**: added `tauri-plugin-log`, writing to
  `%LOCALAPPDATA%\com.frost.mxbikes\logs\`. Startup logs the app version and the
  data/log dir paths, and shop session/login/download failures are now logged.

### Added
- **First-launch welcome tour**: a 3-slide intro overlay (what MXB App is →
  browse & install → FrostMod) shown once on first launch before folder setup,
  tracked via a `mxb:welcomeSeen:v1` localStorage flag. New
  `Components/Welcome/Welcome.tsx`.
- **Windows executable publisher & metadata**: the installer and the `.exe`
  version info now carry a publisher ("Frost"), copyright, homepage and
  description so Windows shows a proper publisher/details instead of blanks.
  Set via `bundle.publisher`/`copyright`/`homepage`/`shortDescription`/
  `longDescription` in `tauri.conf.json`. (Does not replace Authenticode code
  signing — SmartScreen may still warn until the exe is signed.)

- **Rich library cards from inside the `.pkz`**: plain-zip tracks and
  bikes now show their **real name, author, length and a preview thumbnail** read
  straight from the archive's `.ini` and preview image, plus the **file size** on
  every card. Preview images (often TGA, which browsers can't render) are decoded
  and downscaled to a small JPEG in Rust. **Locked `.pkz` are
  detected and skipped gracefully** — they show a lock badge with just name + size.
  Parsing is lazy per card (list paints instantly) and cached to disk. Backed by a
  new `get_pkz_meta` Tauri command + `pkz` module (`image`/`base64` crates), with
  `size` added to the `InstalledMod` model.

- **MX Bikes Shop downloads**: a new **Shop** tab lets you sign in to
  mxbikes-shop.com and install the tracks you've **already purchased**
  ("All My Downloads") with the same one-click download → extract → place flow and
  "Installed" badge as Browse. Sign-in happens in a real WebView window (your
  password never touches the app); the captured session is persisted so you stay
  logged in across restarts, with a Log out button. Backed by new `shop_*` Tauri
  commands, an authenticated shared `reqwest` client, and a reusable
  `download_and_place` install helper shared with the free catalog.

### Fixed
- **Install destination picker for bike liveries**: the folder list is now
  **scrollable** and no longer overflows the popup, long bike names **truncate**
  instead of cutting off, and it's a **command-style search** — probable bikes
  (matched from the mod name) show under "Probably" at the top, with a search box
  to find any bike.

### Added
- **Start FrostMod without restarting the app**: if FrostMod isn't running, a play
  button appears on the sidebar status pill and in Settings → FrostMod to launch it
  on the spot.

### Added
- **FrostMod is managed in-app**: MXB App now **downloads FrostMod** from its GitHub
  releases, **runs `frostmod.exe`** hidden in the background so it's connected as
  soon as the app opens, and **updates** it — no manual setup. Settings → FrostMod
  shows the installed vs latest version with an Install / Update button and a
  "Run FrostMod automatically" toggle, and a first-run prompt offers to set it up.
  The managed process is stopped on a real Quit. (Injector is Windows-only; the
  manager no-ops elsewhere.)
- **Runs in the background like Discord**: closing the window now hides MXB App to
  a **system-tray icon** (Show / Quit menu) instead of quitting, so it keeps running
  and FrostMod stays connected. **Launches at login** by default. Both are
  toggleable in Settings → **General** ("Keep running in the background", "Launch at
  startup"). Backed by a tray icon + `WindowEvent::CloseRequested` intercept and the
  `tauri-plugin-autostart` plugin; prefs persist in the app config (default ON).
- **"Made with ❄ by Frost"** credit in Settings → About, linking to the author.

### Changed
- **Release assets get clean names**: a CI finalize step renames the ugly
  `MXB.App_0.1.0_x64-setup.exe` to `MXB-App-0.1.0-x64.exe` (and the `.dmg`
  likewise) and repoints `latest.json`, so downloads look trustworthy. Signatures
  are over file content, so self-update still verifies.

## 2026-07-14

### Added
- **Windows install wizard**: the Windows build now ships a branded **NSIS**
  installer (welcome → license → install → finish) instead of a bare bundle.
  Installs **per-user with no admin/UAC** prompt, uses the snowflake app icon, and
  shows the MIT license. Configured in `tauri.conf.json` (`bundle.windows.nsis`);
  MSI dropped from the targets.
- **Auto-update**: the app checks GitHub Releases on launch (quietly) and offers
  **"Restart & update"** via a toast when a newer signed build exists; a manual
  **Check for updates** button lives in Settings → About. Backed by the Tauri
  `updater` + `process` plugins, signed release artifacts (`createUpdaterArtifacts`),
  and a `latest.json` published by CI. Requires the `TAURI_SIGNING_PRIVATE_KEY`
  secret and a published release to take effect.
- **App icon**: a snowflake mark on an icy gradient badge, generated into
  `src-tauri/icons/*` (`.ico`, `.icns`, PNGs) — this is what shows on the
  taskbar/dock and the `.exe`. The in-app UI is unchanged.
- **Platform-adaptive title bar**: on macOS the window now uses native
  decorations with `titleBarStyle: "Overlay"` (new `tauri.macos.conf.json`), so
  it gets real traffic-lights, rounded corners and the native shadow, and our
  custom window buttons are hidden. Windows keeps the frameless custom title bar
  and its Windows-style controls, unchanged.
- README: roadmap entries for **bike + rider liveries** and **auto-update**.

### Fixed
- The product name still read "MXB App by Frost" in `productName` (the name shown
  on the taskbar and the installed `.exe`) and in the window title — both are now
  **MXB App**. Remaining in-app copy that called the app "Frost" (title bar,
  Setup, install/blocked-host text) now says **MXB App**. (FrostMod, the separate
  live-reload tool, keeps its name.)

### Changed
- README tech stack updated to Tailwind + shadcn/ui + lucide + Sonner (was MUI).

## 2026-07-13

### Added
- **UI redesign**: a dark, Apple-clean rebuild of the whole UI on Tailwind +
  shadcn/ui, replacing MUI. A permanent **left sidebar** (Browse / Library /
  Settings) with a live install badge, a persistent **global install indicator**
  and **FrostMod status pill** that survive navigation, and the game path.
- **Settings screen** (new): game folder (change / auto-detect + re-scan),
  appearance (Light / Dark / System theme), FrostMod status + reload, and about.
- **Install popup** on "Add to Library": pick the destination folder (with mod
  counts, remembered per category) and choose a download mirror (default
  pre-selected, browser-only hosts flagged) before installing.
- **Toast notifications** (bottom-right) for install success/failure and
  uninstall, replacing inline alerts.
- **Library actions**: per-mod context menu with Move to folder, **Show in
  Explorer**, and **Uninstall** (moves the file to the Recycle Bin via new
  `reveal_in_explorer` / `uninstall_mod` Tauri commands + the `trash` crate).
- **Mod Detail** right-rail install surface with a live stage chain
  (Resolve → Download → Extract → Place → Reload) and a guided 2-step
  blocked-host flow for browser-only mirrors.
- README release badges: latest release, release date, and total download count
  (dynamic via shields.io, GitHub-backed), plus MIT license and Windows x64
  platform badges. Added a root `LICENSE` file (MIT).
- **FrostMod live-reload integration**: when you add a mod, the app now signals a
  running [FrostMod](https://github.com/Frostn1/frostmod) to re-scan the mods
  folder so new tracks/bikes appear in-game without a restart. Works by setting
  FrostMod's own `Local\FrostModReload` Windows event (the same trigger as
  pressing **R** in its console) — no changes to FrostMod required. The mod
  detail view shows whether FrostMod picked it up live or isn't running, and new
  `frostmod_reload` / `frostmod_running` commands back a manual trigger + status.

- **Right-click actions**: right-clicking a mod in **Browse** offers *Quick
  install*, *Open details*, and *Select*; right-clicking a row in **Library**
  opens the same Move / Show in Explorer / Uninstall menu as the 3-dot button.
- **Quick install**: installs a mod straight from Browse with no detail page and
  no dialog — it resolves the best direct mirror and reuses the remembered (or
  auto-guessed) destination folder, then reports where it landed via a toast.
  Browser-only hosts (MediaFire/Mega) can't install silently and are skipped
  with an explanation.
- **Multi-select + bulk install** in Browse: select mods via the card checkbox or
  the right-click menu, then *Quick install N* from the selection bar
  (with *Select all* / *Clear*).
- **Install queue**: installs still run strictly one at a time, but extra
  requests now queue and drain in order, with a "+N queued" line on the sidebar's
  install card.

### Fixed
- Mod Detail screenshots rendered squashed: the gallery and thumbnail strip are
  flex children of a scrolling column, so they were being **shrunk** instead of
  scrolled and lost their 16:9 height. Pinned them with `flex-none`.
- The **GitHub / Changelog links in Settings** pointed at a non-existent
  `Frostn1/frost` repo — corrected to `Frostn1/mxb-app`, and the About line now
  reads "mxb-app" rather than the old product name.
- MediaFire mods were mis-detected as auto-installable because the host label is
  written "Media Fire" (with a space) — downloads are now classified by **URL**,
  so blocked hosts correctly open in the browser instead of failing.

### Changed
- Navigation moved from top tabs to the left **sidebar**; the theme toggle moved
  from the title bar into Settings → Appearance. **Setup** is now a single step.
- Clearer download UI: one **official one-click** option; other links are labeled
  (a dedicated-**server** build is called out as "not needed for normal play"
  rather than "mirror"); the **Import** step only appears when a blocked host is
  used.
- Enabled **text selection** and added a **Copy** button on error messages.

### Removed
- MUI, Emotion, and all per-component SCSS; the top-tab `Header`, the `Footer`,
  and the old `LoginPage`/theme are replaced by the sidebar shell, Settings, and
  a token-based Tailwind theme.

## 2026-07-12

### Added
- **Release CI** (`.github/workflows/release.yml`): tagging `v*` (or a manual
  dispatch) builds Windows + macOS bundles with `tauri-action` and attaches the
  installers to a draft GitHub Release.
- **Import a file**: for hosts that block in-app downloads, open the download in
  the browser then import the downloaded file — the app extracts and places it
  into the right folder just like a normal install (`import_file` command).
- Download retries and full error-cause reporting on failed installs.

### Fixed
- Diagnosed installs failing with "error sending request for url …":
  **MediaFire's download CDN blocks all non-browser TLS clients** (verified
  across rustls, native-tls/SChannel, curl and Python — only real browsers get
  through). No TLS backend can bypass it, so MediaFire/Mega now fall back to
  browser download + Import. Auto-installable hosts (**Google Drive**, direct
  links) are shown first as the one-click option.

### Changed
- README: added Download, build-status badge, and Releases (how to cut one)
  sections.
- Renamed the app to **MXB App by Frost** (window title, title bar, header).
- Replaced the macOS traffic-light window buttons with **clean Windows-style
  controls** (minimize / maximize / close, red close hover).
- The Library now scans **recursively** and lists every installed `.pkz` with
  its sub-folder, so tracks/bikes nested inside folders show up.
- Kept **rustls** TLS (native-tls's SChannel failed the handshake on Windows).

## 2026-07-06

### Added
- **Browse & search** mods from mxb-mods.com in-app, with category filters,
  **"Load more" pagination**, and a mod detail page with an image gallery.
- **Add to Library**: one-click download → extract → place into the MX Bikes
  folder, with live progress. Resolves MediaFire and Google Drive links
  (including large-file virus-scan confirmation); extracts `.zip`/`.7z`/`.rar`
  and places `.pkz` files.
- Multiple download hosts on a page are shown as a primary "Add to Library"
  button plus per-host mirrors.
- **Bikes** mod type alongside Tracks, via a type switcher in the header;
  Browse, install, and Library are all per-type.
- **"In library" badges** on browse cards and the detail page (fuzzy name match
  against installed files).
- Loading skeletons, an error "Retry" button, and persisted light/dark theme.
- HTTP timeouts (30s API, 15s connect) for resilience.
- Swappable `ModSource` trait in the Rust backend (mxb-mods.com implementation
  via the WordPress REST API + download-page HTML parsing).
- Native folder picker for choosing the MX Bikes path during setup.
- Rust unit tests for REST/HTML parsing and download-link resolution.
- `CHANGELOG.md` and a real `README.md`.

### Changed
- **Upgraded Tauri v1 → v2** (config schema, capabilities/permissions, plugin
  system; `shell` + `dialog` plugins).
- **Converted the frontend from JavaScript to TypeScript** (typed API layer and
  shared types mirroring the Rust structs).
- Rebranded the app to **Frost** (was "MXBMM" / "The MXB App").
- Install placement is generalized to a per-type subfolder (`mods/tracks`,
  `mods/bikes`), configurable in one place in the frontend.
- Config now lives in the OS app-config dir instead of a cwd-relative
  `.config.json`.
- The Library is a proper per-type grid with manual refresh.
- Updated dependencies (MUI 6, React 18.3, Vite 5, current Tauri 2 stack).

### Removed
- Unused dependencies: Mantine (`@mantine/*`, `postcss-preset-mantine`), `axios`,
  and `path-browserify`.
- Dead/broken `src-tauri/src/config.rs` (replaced with a working config module)
  and a stale `.config.json` dev artifact.
