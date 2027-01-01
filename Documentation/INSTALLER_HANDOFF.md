# Installer checkpoint

## macOS file permissions · revision r8

- macOS bundle build 208 pins engine 0.2.1 at
  fd35d78ee14824ced7a566a4b5dd8455c564345e. The published translation number
  stays 0.2.1. Existing Windows r6 archives keep their original provenance.
- Record the actual Unix mode of Assembly-CSharp.dll before applying the
  patch. The pinned clean Steam build 20535215 on KINGSTONMAC has mode
  0755. After removal, compare content hashes and permission modes for the
  original tree and verify its full path inventory.
- The engine persists the original mode per destination and the before
  and after modes in each journal. A pre-0.2.1 receipt may not know the
  original permission bits. When no original mode is available the engine
  preserves the mode of a present file.

## Contact message · Windows r6 and macOS r7 (historical)

- Added an English invitation to request help with the mod or suggest another
  game for translation above the contact row on both platforms. The macOS
  bundle build is 207. The SwiftUI render is
  dist/native/r7/preview/macos/ready.webp, SHA-256
  318de5b9f66dd7ca25c524f9e6ea202e3e9b8c60a380cfee964971cd3e7d29a5.
- Install fresh Steam test inputs on the external drive. On this Mac the
  library is KINGSTONMAC. Windows uses its ordinary guest Steam library
  with the VM disk on that same external drive. Verify the location and
  fresh download before using a copy as a clean control.
- The preceding macOS r6 passed Russian page selection, install, launch
  from the installer, a second Steam launch with the app unavailable, and
  selection priority when opened from the Chinese archive. Uninstall restored
  the original assembly bytes and removed the translation. It changed
  Assembly-CSharp.dll from mode 0755 to 0644, so complete restoration
  remains a failing acceptance check. The contact change does not alter
  transaction behavior. Keep r6 evidence separate from r7.

## macOS picker and footer cleanup · revision r6 (historical)

- Removed the Steam and globe glyphs from the macOS pickers. The Website
  link has a text label. The bundle contains the four remaining contact
  glyphs. The Windows installer remains at r5.
- macOS bundle build 206. The inert SwiftUI render is
  dist/native/r6/preview/macos/ready.webp, with SHA-256
  17ce976a97a675be9d65a17811d8dfcb8bcbac0f72642d2cef2d030cd7e23795.
  See its adjacent receipt for the original. Steam installation and launch
  on the exact r6 package are pending acceptance.

## macOS compact footer · revision r5 (historical)

- Ported the approved Windows layout to SwiftUI and retained the previously
  approved macOS application icon. Both platforms carry installer r5, with
  macOS bundle build 205 and translation 0.2.1. The engine and game inputs
  retain their existing pins.
- The native SwiftUI render uses synthetic state and covers Install,
  Launch Game with secondary actions, and a reduced window with a log
  and an error. The reference is
  dist/native/r5/preview/macos-aligned/ready.webp. Its 1280 × 802 WebP
  SHA-256 is 1bcc0d9eea8a0979bab17d3f9731a1a2b88425b389fb10db985bae0498c8e264.
  Each preview has an adjacent provenance receipt.
- The distributable is a ZIP with a universal (arm64 and x86_64) .app,
  ad-hoc signed, for macOS 14 or later. The 30 page variants preserve
  the locale marker in the outer app name. See Installer/README.md.
- Actual first launch, native input, installation on a disposable matching
  Steam copy and localized game launch require separate acceptance.
  The SwiftUI renderer does not execute installer operations.

## Windows compact footer · revision r5 (before the macOS port)

- Windows alone advances to r5. Keep macOS at r4, translation 0.2.1,
  engine 0.2.0 and the existing download-language order.
- The owner approved the compact footer design from
  dist/native/r4/preview/windows/compact-footer/Sonic-Windows-concept.webp.
  The reference uses example data and simulated controls. Its 1280 × 856
  WebP (quality 80, no crop) has SHA-256
  25608bdeb4ad176d1f3707fce786fad52b865567ce60be44e95740e641902c78.
  The 1644 × 1100 PNG source has SHA-256
  f84c3c37a2b450bd7bc32038d4438ae03cede180f2404ade3355575658a6bcd7.
  The six SVGs under Installer/icons match the reference inputs.
- Native Win32 now draws the two panels, fields, state-dependent primary
  action and five contact links. The system supplies the title bar.
  The layout tests cover 32 state combinations at seven scales (100–300%)
  across three work areas, including Reinstall without Uninstall.
- Windows 11 ARM in Parallels reported stopping. Native visual comparison,
  mouse and keyboard checks, real Steam installation and game acceptance
  remain pending. Use the exact r5 page ZIPs and matching plans from
  dist/native/r5/pages-windows. Keep the website and published files unchanged
  until the separate release workflow.

## Download language · revision r4 (historical)

- Translation 0.2.1, engine 0.2.0 at 7a26086f11a08bf87a5d081d03a16045167e3771.
  The basename-v1 contract uses the actual outer .app or Windows EXE name.
  Restore the verified installed locale per copy, then try the page hint,
  OS preferences and manual selection. Refresh keeps a pending override.
  A missing match never installs the first language by default.
- See Installer/README.md for the neutral base, page-specific plans and
  archived ZIP identities. Keep r3 evidence separate. The approved macOS
  layout and icon are retained with updated revision text and a placeholder
  in the existing picker when no language matches.
- Rust tests exercise all 30 hints with both extensions and an explicit
  override. The bank tests still substitute the original game assembly.
  Real installer launches, OS preference discovery on each platform,
  game acceptance, Windows design approval and site rollout remain pending.

## Native engine migration · 2026-12-31

- Canonical game source started at d9213cfbc4b650f73be80e46c54a340f26fd941a.
  Engine 0.1.0 is pinned to 24e49223eab5522067128465bc3db61cc5e06af4.
  Build unmodified 0.2.1 translation data with the new r3 installer label
  for each platform. The two historical platform archives remain unchanged.
- Anton selected single mode for this pilot. The previous all-language layout
  was viable but installed all locale pairs and fonts. The new manifest selects
  one pair, one font, the font license, runtime DLL, verified assembly delta
  output and active-locale.txt. Both distributions contain all 30 languages.
  English remains the source. No translation, glossary, texture or font edits.
- Steam 2324650, base build 20535215. All automatic and manual paths must
  match a registered ACF. Retain Steam launch only for an unambiguous copy.
  Windows uses the game EXE as the transaction lock. macOS also checks app.info.
  Each platform requires its own pristine assembly hash or verified prior state.
- Legacy unified receipt locations are .vn-revival under the game on macOS
  and the per-path LocalAppData/VNR/2324650 hash on Windows. Adopt only an
  exact 74-file generation with the verified original backup. Retire its known
  metadata after adoption. Block interrupted old transactions and development
  patches. New transactions use the per-copy .vnrevival store.
- The owner approved the macOS window and original app icon from the inert
  SwiftUI proposal. View source SHA-256
  681ba9f1b4e9414174dfbe4c790b0ecb0f1aa5952ea1507bf1f5148e51216415,
  icon 285d1b9f42a65d2c77d919d10c04794c3a6ca72439ed7dd2b08f4f2861d060b8.
  Preview PNG 5c5e66f344a0edc26cc61194b57a0867c60a1f5c32ad9ef8ee9efbe453bb59a3,
  1520×1020 rendered with example data. WebP 1280×859, quality 80, no crop,
  73db9abe5c7d23637589599f385408bf579f9be2063b1b10dddbad70d1c66bcb.
  The Windows window uses the historical Win32 palette and original icon.
  Its render and owner approval are pending.
- See Installer/README.md for builds and checks. The ARM Mac test switched
  through 30 locales in each restored bank on disposable file trees. The test
  substitutes original and patched assembly bytes, the process guard and the
  OS layout. A separate macOS xdelta test used synthetic inputs. Receipt
  inventory and shared adoption were tested separately. There is no claim
  that the real platform deltas, legacy migration or game startup passed.
- The background check uses the game's translation page and platform link.
  The current page exposes the shared version. It omits a reliable numeric
  platform revision. Same-version update notifications remain pending a site
  contract. Offline failure is silent. No site or upload changes were made.
- The acceptance plans cover both platforms. Game and installer launches are
  outside development authority. No local Steam installation was available and
  the Parallels VM was stopping. Runtime acceptance, visual checks, release
  packaging for Windows, publication and final archival remain pending.

## Historical unified installer

- Project: `/Users/antonkrutov/Desktop/The Murder of Sonic the Hedgehog Localization` on canonical `main`.
- Target: Steam App ID `2324650`; payload baseline build `20535215`, game `1.01`, Unity `2021.3.9f1`. Later Steam Build IDs are accepted when every touched game file remains hash-compatible with this baseline or with the verified prior VN Revival receipt.
- Coverage: all 30 canonical non-English VN Revival locales are editorially accepted and packaged with their prepared fonts. Each locale contains 3,547/3,547 translated text units with no missing runtime IDs.
- Selection: the user chooses the active locale in the installer. One application bundle contains all 30 variants; rerunning it safely switches the installed locale.
- Platform payloads: macOS and Windows each use one platform-specific `Assembly-CSharp.dll` delta with the same shared managed runtime and compressed external story/runtime data for all 30 locales. Ten prepared fonts are shipped once; the selected locale's font is loaded directly from its bundled file so TextMesh Pro can access font data. No Unity scene, story asset, Addressables bundle, catalog, inventory bundle, or texture is rebuilt. The 2026-09-23 macOS ZIP is 62,977,598 bytes (SHA-256 `4042441e88b74f4c65d275477cb4569af2a3e922c2979c38b3e7648371a7bad7`); the Windows ZIP is 61,926,046 bytes (SHA-256 `f0ae56b31da739a7190bca9ac43a70001ee12cc7131afc073f90ff7f10638086`).
- Safety: Steam library and manifest discovery, App ID validation, per-file update compatibility, permanent original backup, ownership checks, staging, recovery, and rollback remain mandatory. A changed Steam Build ID is not rejected by itself: exact original/payload/receipt SHA-256 values decide whether the shared assembly patch remains safe. If an update changes the managed source assembly, installation aborts before replacing game data and a refreshed patch is required. The legacy Windows Russian smoke-test layout is transactionally restored from its verified backups before the compact runtime is installed; any receipt, installed-file, or backup mismatch aborts without changing the game.
- Images: localized textures are deliberately deferred by owner instruction. `BuildManifest.json` records `imagesModified=false`; the ten text-bearing PNGs remain original English assets.
- Provenance: the French fan patch remains research-only and none of its files or wording are shipped.
- Release gate: `Scripts/release-audit.sh` validates all 30 locale manifests and payload artifacts, runs Python and Swift fake-folder tests, builds a universal arm64/x86_64 app, and verifies its signature.
- Runtime/visual status: every compressed story was verified by stable Ink path against all 3,335 canonical story translations, every locale data file was checked against all 212 non-story runtime units, and both managed assemblies pass Mono IL verification. On 2026-09-23, a disposable copy of the Steam macOS game with the rebuilt runtime rendered all four Russian main-menu labels; its isolated Unity log contained no font-loading error. The installed game was not modified for this check. Windows in-game rendering and the other 29 locales have not received a fresh visual pass for this fix.
- Windows status: the native Win32 installer is stored under `Windows/`, uses the game icon from `App/App.icns`, presents its interface in English, lets the user select any of the 30 locales, and includes a validated manual game-folder fallback. `Scripts/build-windows-runtime-payload.py` builds the compact shared payload, `Scripts/test-windows-runtime-payload.py` validates all 30 packs, `Scripts/build-windows-installer.sh` compiles the installer beside the single payload copy, and `Scripts/test-windows-installer.ps1` exercises legacy migration, locale switching, complete shared-file ownership, a compatible post-Steam-update reinstall, rollback, and foreign-file refusal against a temporary fake Steam library.
