# English-Only Repository Design

**Slug:** `english-only`
**Status:** Confirmed by the user on 2026-12-16 through AskUserQuestion.

## Goal

Remove all Chinese text from the repository. The application, the CLI, the docs, the tests, the scripts, and the CI files use English only.

## Decisions

| Topic | Decision |
|---|---|
| Scope | Everything tracked in Git: Vue UI, TypeScript, Rust strings and comments, Rust and JS tests, scripts, CI workflows, `.cursor`, `.github`, `AGENTS.md`, `.gitignore`, `Info.plist`, `index.html`, all docs, READMEs. |
| UI i18n | Remove fully. Inline the English text from `src/locales/en.ts` at every `t()` call site. Delete `src/lib/i18n.ts`, `src/locales/en.ts`, `src/locales/zh-CN.ts`, the language setting in `GeneralSettingsView.vue`, and `tests/i18n.test.mjs`. Replace `{name}` placeholders with template literals. |
| README | Replace `README.md` content with the `README.en.md` content. Delete `README.en.md`. Remove the language switch links. Update every link to `README.en.md`. |
| Session history headings | `src-tauri/src/tools/history/markdown.rs` writes and reads English headings only. No legacy Chinese heading support. Existing session files with Chinese headings lose initial-input and checkpoint parsing. |
| Multi-byte test data | Replace Chinese test data with plain ASCII English text. Update the assertions to the new byte and char positions. |
| Branch | Work on `main`. Plan slug `english-only`. |

## Translation rules

1. Where `src/locales/en.ts` has an English string for a key, use that exact string.
2. Otherwise translate the Chinese meaning into short, plain English.
3. Keep identifiers, API names, JSON keys, CLI flags, error codes, and file paths unchanged.
4. Keep Markdown structure, code blocks, and links. Translate only the human-language text.
5. Where a Chinese full-width punctuation mark sits in a string, use the ASCII equivalent.

## Out of scope

- Untracked or ignored paths: `node_modules/`, `.gitnexus/`, `build/`, `docs/plans/`, `src-tauri/target/`, `src-tauri/gen/` if ignored.
- User data on disk, such as stored history files and settings.
- Behavior changes other than the language of text and the i18n removal.

## Risks

- GitNexus impact for `t` in `src/lib/i18n.ts` reports CRITICAL risk with 254 impacted symbols. The removal touches every UI view.
- JS tests read Rust sources and Rust tests read UI sources. A translation in one phase can break a test owned by another area.
- Old session history files lose heading-based parsing.

## Acceptance

- `rg -l --hidden -g '!.git' '[\\p{Han}]' .` from the repository root, with Git ignore rules applied, prints no path outside `docs/plans/`.
- `pnpm run verify` passes.
