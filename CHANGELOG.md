# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.0] - 2026-12-08

First public release.

### Added
- Tabs, one per file; opening a file twice focuses its tab.
- Find and replace (`Ctrl/Cmd+F`, `Ctrl/Cmd+Alt+F`) with highlighted matches,
  match count, case toggle and undoable replacements.
- Opens Markdown, config, web, source code, scripts and plain text files, by
  drag and drop, from the command line or by double click (file associations).
- English and Spanish interface (`--lang`, `FLASHPAD_LANG` or system language).
- `--demo` mode with made-up documents, `--version` and `--help`.
- The window appears only once the UI is painted, so there is no blank flash.
- Closing the window ends the process; unsaved changes are confirmed first.
