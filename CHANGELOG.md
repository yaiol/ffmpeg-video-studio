# Changelog

## 2.0.5 — 2026-12-26

- Templates: save the Batch panel's choices under a name and set them all at once from a drop-down at the top of the panel; a new Templates tab in Settings manages them
- Settings > General exports the settings and the effect favourites to a file and imports them back; what was there is kept in the app's data folder, and another app's file is refused
- The app reopens on Work or Batch, whichever was left, unless a file is given at launch
- Stop takes the place of Encode while a run is going
- The Windows installer says when the app is open, instead of ending without replacing it
- The player's close button is at the right end of the title row
- The Tags icon is now a tag
- The "Show news from yaiol" checkbox and the Log file button are laid out as in the other apps, and the status line is slimmer
- The repository carries the MIT licence

## 2.0.4 — 2026-11-22

- The Windows installer asks whether to install for everyone on the computer or only for you. "Only for me" needs no administrator prompt, and an update keeps the mode and folder of the install already there
- /ALLUSERS and /CURRENTUSER choose the mode from the command line, with or without /S
- Uninstalling removes the Start menu entries, desktop shortcut and Settings entry that belong to that install, and asks for administrator rights only for an all-users install
- The colour picker's chosen swatch no longer keeps its ring after you pick another one
- The colour picker opens above the rest of the window, and the saturation and hue pointer positions are whole numbers
- The colour picker's Cancel, Apply and eyedropper labels have English defaults

## 2.0.3 — 2026-11-15

- A converted file plays inside the app: a finished row has a play button that opens a player with the video's picture, a position slider, previous, play / pause, stop, next, the volume and close. When a file ends, the next converted file of the list follows, and every format ffmpeg reads plays
- The player sits above the batch list; in the work view it takes the place of the preview until it is closed
- A finished row has a Show the file in its folder button, which opens the file manager with the file selected. It replaces the Open the output folder button
- The Convert button is now a labelled Encode button
- The work view has a Stop button beside play: it stops the playback and goes back to the start of the cut, or of the file when there is no cut
- The work view's buttons that set the start and the end of the cut, go to the start and the end, and clear the cut are drawn as icons instead of characters
- The work view's file list shows a small picture taken from each video
- The sound band under the film strip is drawn with finer bars
- The macOS build installs the dx CLI built for the runner's own processor and checks that it starts

## 2.0.2 — 2026-11-14

- New reminder button in the title bar when a newer version is out: it stays after the new-version card is closed or hidden with Don't show again, and a click reopens the card with the release notes and the download link
- New News button in the title bar while yaiol has an announcement for the app: a click reopens the announcements, including the ones hidden with Don't show again. It does not appear when Show news from yaiol is off
- Don't show again can be undone: reopen a card from its title-bar button and untick the box, and it shows again at the next launch
- A video file given to the app when it starts (another program opening the file with it, or a path on the command line) is added to the work view
- The About page and the package carry a new one-line description of the app, and the Settings button's tooltip reads "Settings" instead of "Open settings"
- The sliders of the effects and the volume slider under the picture have a new look

## 2.0.1 — 2026-11-13

- The app draws its own title bar: the app icon, then Settings, Help and GitHub at its start, the name and version in the middle, and minimize, maximize and close at its end; the header under it keeps only the view and file buttons
- On Windows the title bar follows the system's title-bar colour, and a right-click on it (or a click on its icon) opens the system's window menu
- The ffmpeg manifest is read from https://apps.yaiol.com/data/ffmpeg.json
- README rewritten, with a logo and a screenshot

## 2.0.0 — 2026-11-06

- The app is renamed FFmpeg Video Studio (it was Video Converter); the installer, the Start menu entry and the settings folder carry the new name
- The work view now has the sound to work on as well: Video Effects and Audio Effects are two lists, each with standard effects as rows with a switch and the rest added from a menu; a sound band under the film strip carries the fades
- Fades are set by dragging a handle at the top of the film strip or the sound band, or by typing the seconds
- Drawers for the sound's channels, equaliser, compressor and level replace long forms; the equaliser and the compressor are drawn as graphs, and the panel under the picture can be hidden
- Channels, level change and loudness are effects of the Audio Effects list instead of preset settings; presets that had a channel choice are converted automatically
- The Encoder setting: a preset can use the default encoder or software, and Settings chooses the default (automatic or software); a button checks the encoders again, and the hardware-specific hint texts and the Quality (QP) setting are gone
- Settings > ffmpeg lets you choose which effects the work view always lists
- A panel shows the exact ffmpeg command for the selected file, with a Copy button
- The batch list shows a small picture taken from each video, and its empty list says to drop video files for batch processing
- Number fields can be dragged with the mouse, and the work view's controls are compact

## 1.5.0 — 2026-10-27

- Effects are now a catalogue of ffmpeg's own effects, grouped by category, with each effect's options shown as ordinary controls; they run in the order listed and can be reordered by dragging
- The fixed turn/flip, watermark and text choices, the separate colour LUT choice and the "Remove the metadata" effect are gone; turns, watermarks, text and LUTs are now ordinary effects from the catalogue
- New Tags choice: keep or delete all tags, with exceptions by name (* matches any run of characters), and optionally remove the chapters; it works on a copied video too
- ffmpeg is installed by the app itself at launch, in a folder shared by all yaiol apps; a machine's own ffmpeg is no longer used, and the effects catalogue is fetched together with ffmpeg
- Settings > General shows the installed and latest ffmpeg versions with an Update button, and a popup shows the install progress
- The destination menu has "Pick Destination…", which saves the folder you choose as a destination
- New Notifications setting: a system notice when a conversion finishes
- A job whose effect names a missing file now fails with that file's name

## 1.0.0 — 2026-10-23

- Initial release
