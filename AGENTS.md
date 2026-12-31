# Project instructions

This repository contains the unified 30-language VN Revival installer for The
Murder of Sonic the Hedgehog. Before localization or packaging work, read
the applicable workstation localization instructions. Select the workflow for the
authorized stage:

- Game-text translation or editorial review: `vn-game-localize`.
- Standalone source/translated glossary work: `vn-glossary-source` or
  `vn-glossary-localize`, respectively.
- Font, texture or screenshot work: `vn-game-fonts`, `vn-game-textures` or
  `game-localization-visual-qa`, respectively.
- Installer development, building or packaging: `vn-game-app`.
- End-to-end localization or an uncertain current stage: `vn-localization`.

Do not load installer/packaging references for a text-only review unless that task
actually depends on an installer boundary. Mandatory shared, source, glossary and
editorial checks below still apply; this routing changes no acceptance gate.

- The supported macOS baseline is Steam build `20535215`, game version `1.01`.
- Detect the game through Steam `libraryfolders.vdf` and
  `appmanifest_2324650.acf`; a manually selected folder must still be tied to
  that manifest and App ID `2324650`.
- Never use the French fan translation as source text for any locale or ship
  any of its files. It is technical research only.
- The owner's single-language decision applies to the new Installer/ path.
  Package all 30 non-English locales and install only the chosen locale, its
  font and required shared files. Persist the exact runtime code. Follow
  vn-game-installer and retain the verified engine pin. Regression: switch
  es to es-419 and verify only the latter story, runtime and marker remain.
  The archived Swift and PowerShell builders retain the previous complete
  installation layout for recovery and migration testing.
- Do not mark a language `ready` until its complete package is reviewed. Do not
  mark `payloadReady` true until all 30 languages, every payload file, and every
  SHA-256 are final.
- Every translation review must include a character-gender pass. For `ru`,
  `uk`, `pl`, `cs`, `bg`, `sr`, `es`, `es-419`, `pt-BR`, `fr`, `it`, `ro`,
  `de`, `el`, `ar`, `he`, and `hi`, check every known-gender speaker and
  reference for inflected verbs, adjectives, participles, titles, professions,
  and role nouns. For all other supported locales, check lexical feminine
  forms, pronouns, honorifics, kinship/address terms, and gendered speech
  markers where the language uses them. Never bulk-replace a masculine form:
  verify the actual referent and scene context first.
- Locale editorial acceptance follows the universal workstation protocol in
  `/Users/antonkrutov/.codex/instructions/game-localization-audit-workflow.md`.
  `Documentation/Localization/AUDIT_WORKFLOW.md` supplies only this game's
  pinned inputs, regression surfaces, and commands; it is not an exception or
  an alternative acceptance algorithm. The sole exception is the
  owner-authorized, one-use character-metadata migration
  `SONIC-CHARACTER-GLOSSARY-MIGRATION-2026-09`, defined in
  `Documentation/Localization/GLOSSARY_AMENDMENT_EXCEPTION.md`. It preserves
  prior semantic coverage only through that document's bounded impact and
  immutable amendment procedure; it grants no broader glossary exception.
  Do not claim that a sample, search, validator, or unchanged percentage is
  the complete semantic audit.
- Never weaken original-file, payload-file, ownership, staging, backup, or
  rollback checks to make an incomplete payload install.
- Do not open the built app for inspection: it starts installation immediately.
- Safe tests must use temporary fake game folders.
- A release build must contain the completed unified 30-language payload. A development
  build may keep the explicit not-ready payload and must fail before touching
  the game.
- Do not modify installed game files or launch the game during development
  without explicit permission.

<!-- BEGIN: unified-screenshot-review -->
## Screenshot review for new work

Use `python3 Scripts/visual-qa/review_screenshots.py` and read `SCREENSHOT_REVIEW.md` before new
native or delivered screenshot review. Keep the coordinator text-only.
New input is prepared as WebP quality 80, longest edge at most 1280 pixels;
originals stay unchanged. Unreadable detail requires a source-bound crop.
Each packet uses one fresh, explicitly pinned non-Astra review process;
never resume/fork an image-bearing chat or load the next packet into it.
Do not start new review jobs through historical per-language CLI queues.
Preserve active jobs, their helpers, captures and ledgers. Migrate only
future work after the old owner has reconciled its output. No game launch,
new review/model request, publication or deployment is authorized by this rule.
<!-- END: unified-screenshot-review -->
