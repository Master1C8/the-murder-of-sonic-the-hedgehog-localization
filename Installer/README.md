# Sonic native installer

The new development path uses the shared Rust engine, a Steam-specific adapter
and native Win32 and SwiftUI windows. Release 0.2.1 supplies the unchanged
translations. The installer revision is r5 on Windows and r6 on macOS. The previous
builders and their original mode remain available for archival recovery.

## Build

Use the canonical game checkout beside the owner's authorized private
VNRevival-Installer checkout. The exact engine commit is pinned in
[build.py](build.py). The public game repository does not mirror engine source.
Use Rust 1.101.0 with aarch64-apple-darwin, x86_64-apple-darwin and
x86_64-pc-windows-gnu targets, Xcode command line tools, Homebrew mingw-w64,
ImageMagick, Python 3.9+ and the authenticated GitHub CLI.
From the game root run the following commands.

~~~sh
python3 -B Installer/build.py all
cd Installer
export MACOSX_DEPLOYMENT_TARGET=14.0
cargo fmt --all -- --check
cargo test --release --locked --target aarch64-apple-darwin --bin sonic-installer
cargo test --release --locked --target aarch64-apple-darwin --lib
cargo clippy --release --locked --target aarch64-apple-darwin --all-targets -- -D warnings
cargo clippy --release --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
~~~

Use the macos or windows build argument to select one platform. Both builders
restore the pinned release inputs through Scripts/restore_archival_inputs.py,
validate the full input tree and generate a compressed bank and compiled index.
Windows output goes under dist/native/r5 and macOS output under dist/native/r6.
The EXE embeds the bank as RCDATA 102. Both
platforms use their pinned xdelta3 helper and license from the restored bank.
The helper runs from a private temporary directory using fixed filenames.
PowerShell, Python and a compiler are unnecessary on the player's machine.

For an approved platform, run the local packaging command from the game root
after pushing clean sources. It rebuilds the application and checks a fresh
extraction including the source manifest. It never launches the installer or
the game and never publishes an archive.

~~~sh
python3 -B Installer/package.py windows
python3 -B Installer/package.py macos
~~~

The generated .vnr-base.zip is the source for localized downloads. Use the
SiteForMods offline builder from the game root with a new output directory.
It produces the exact ZIPs and plans used by the acceptance checker, plus
record.json for matching website evidence. The original platform plans
supply the complete inventory. Never distribute the neutral base as a variant.

~~~sh
game="$PWD"
(cd ../SiteForMods && node --import tsx scripts/prepare-installer-downloads.ts \
  "$game"/dist/native/r5/Sonic-windows-*.vnr-base.zip \
  "$game/Installer/acceptance-windows.json" "$game/dist/native/r5/pages-windows")
(cd ../SiteForMods && node --import tsx scripts/prepare-installer-downloads.ts \
  "$game"/dist/native/r6/Sonic-macos-*.vnr-base.zip \
  "$game/Installer/acceptance-macos.json" "$game/dist/native/r6/pages-macos")
~~~

## Window design

The Windows dialog uses native controls and a custom Win32 drawing layer.
Keep the contact row as five icon links with labels, tooltips and keyboard focus.
Windows.rc defines the tab order. src/desktop/layout.rs positions each control
in an 822 × 515 client area at 96 DPI, scaled to fit the current monitor.
The binary unit tests check control IDs, visibility and rectangle intersections.
On Windows, check the actual text, icons, focus, hover and dropdowns at multiple
display scales. Verify the status stays clear of Uninstall and Reinstall with
details collapsed, then expand the log and check Copy Log, Save Log and Cancel.
Check the bottom links in both views.

The macOS dialog uses the same palette and window proportions with SwiftUI
controls and an AppKit title bar. Both pickers and the Website link use text
labels. Discord, Telegram, Email and GitHub retain their icons. When the window moves to
another display it fits that display's work area. Use Installer/preview.py
with a new output directory to render the SwiftUI view with inert controls,
including the smaller log view. The renderer does not link the installer or
launch Steam.

## Player flow

Close the game. Select the registered Steam copy or browse to its folder.
Check the proposed language and select Install. The installed language of
this copy wins, followed by the page marker in the EXE or outer app name
(for example [ru]), then preferred OS languages. If none match, choose a
language manually. A manual selection overrides the proposal. The UI remains
English. Renaming the ZIP does not affect this choice. After a successful installation, Launch
Game opens Steam. If several copies are registered, launch the intended copy
through Steam directly. Reopen the installer to change language, repair, recover
or uninstall. Show Details exposes the session log. No log is sent automatically.

The installer requires Steam App ID 2324650 and a compatible original assembly.
It checks the current Steam registration even for manual choices. An unknown
file blocks the affected transaction. Migrate imports the verified unified
0.2.1 receipt and original backup before switching to a single language.
Development patches, damaged backups and interrupted old transactions require
separate recovery. Preserve their files. Never overwrite a changed installation.

The archive includes every eligible locale. Each installed generation consists
of the patched assembly, runtime DLL, font, font license, locale data, story
and active-locale.txt. The existing runtime consumes this marker on normal
startup. The installer is not a background service. For actual acceptance and
remaining checks see the [checkpoint](../Documentation/INSTALLER_HANDOFF.md).
