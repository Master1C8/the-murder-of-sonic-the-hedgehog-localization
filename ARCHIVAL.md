# Source-only archival

Keep final authored overlays, glossary/source inventory, fonts/licenses, native source and rebuild tools. Generated binary payloads are pinned to accepted installers instead of retaining duplicate payload/font trees locally.

## Restore and build

```sh
python3 -B Scripts/restore_archival_inputs.py
zsh Scripts/build-app.sh
zsh Scripts/build-windows-installer.sh
```

Both normal builders automatically restore their missing payload first. Requires Swift 6/macOS Command Line Tools, Python 3.9+, MinGW-w64 and the image/resource tools declared in those scripts. `archival-inputs.json` pins both release archives and all 214 extracted files; authenticated cold restoration reproduced all hashes. Both normal builds passed on 2026-11-03 (`sonic-macos-build`, `sonic-windows-build`) with these identical inputs.

Public release `release-0.2.1-e8eba473d34a` in `Master1C8/the-murder-of-sonic-the-hedgehog-localization` retains the accepted installers and compact evidence. `ARCHIVAL-EVIDENCE.json` indexes detailed historical audit data and extracted image references in Git revision `82cf5dd277cea0e25a0a1cf7ebb3e91cd420a9a7`. Inspect them with `git show REV:path` or restore exact prerequisite paths before using an older full Unity-patch recipe. Changed game patches also require the matching original installed game; GitHub does not redistribute the game.

After verification remove restored LocalizationPayload directories, `.build/`, `.build-app/` and `dist/`. Keep authored overlays, glossary, editable fonts/assets, source inventories, current tools and Git metadata. A rebuild does not imply new runtime acceptance or deployment.

## Native installers, 2027-01-02

VN Revival serves the 0.2.1 Windows r6 and macOS r8 installers through its
locale-specific download routes. The unpublished GitHub draft
`source-archive-0.2.1-r6-r8` retains one exact base ZIP per platform and the
indexed Steam acceptance evidence. [archival-native.json](archival-native.json)
pins those files, their byte counts and SHA-256 hashes, the shipped source
revisions, and the current rebuild dependency. The older public GitHub
release remains the build input pinned by `archival-inputs.json`.

Use the canonical game checkout and the private shared engine checkout beside
it. The current native builder requires the exact engine commit in
`Installer/build.py`. If the shared checkout is idle and clean, use that
revision for the build and restore its original branch afterward. Use the
prerequisites in [Installer/README.md](Installer/README.md).

```sh
python3 -B Scripts/restore_archival_inputs.py
python3 -B Installer/build.py all
```

The current source builds both platforms with the current engine pin. The
exact shipped Windows r6 came from the earlier game and engine commits listed
in the manifest. Restore the published bases directly from the GitHub draft
when exact delivered bytes are required. For release evidence, the ZIP's
`inventory.json` maps project-relative paths to `objects/<sha256>`. Verify each
object before restoring it into a scratch directory. The inventory preserves
one copy of identical original and prepared frames while retaining all recorded
source paths and review results. The publication receipts verify the released
downloads separately from the saved Steam and visual review findings.

Verification restored all 214 pinned legacy payload members from GitHub.
Both language banks matched the published installers byte for byte. The
normal Windows and universal macOS builds passed with a fresh compiler cache.
The archived macOS app passed signature and architecture verification. The
shared engine checkout returned to its original `main` revision.

Source-only cleanup remains pending for the local visual review workspace
and its unresolved findings. The draft evidence retains the indexed reports
and original frames for the recorded cases.
