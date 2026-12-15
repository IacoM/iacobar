# Changelog

All notable changes to Iacobar. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[semantic versioning](https://semver.org/).

New work goes under **Unreleased**; when a version is published, that section
gets the version number and the date.

## [Unreleased]

## [0.3.0] - 2026-12-15

### Added
- **English interface.** Every text of the bar, the panels and the settings is
  available in Italian and English. New *Language* setting in the bar settings:
  *System* (Italian when Windows is in Italian, English otherwise), *Italiano*
  or *English*. Dates, times and numbers follow the chosen language, and so do
  the messages that come from the Windows side (errors, dialog titles).
- The GitHub installer can show its screens in English too.
- Microsoft Store (MSIX) version, not published yet: when Iacobar runs from the
  Store package, updates come from the Store and *Start with Windows* uses the
  package's startup task. `scripts\release.ps1` also builds the MSIX and, with
  `-Publish`, creates the GitHub release and submits the MSIX to the Store.
- The Windows taskbar comes back when Windows ends the session (sign-out,
  shutdown).
- Screenshots in the README.
- **The Windows taskbar no longer stays hidden after a forced close.** A small
  guard process starts with the bar and, if the bar is killed (Task Manager)
  or crashes without cleaning up, immediately gives back the Windows taskbar,
  the reserved screen space and the notification-area icons.
- Issue forms on GitHub for bug reports and feature requests.
- **Window count on icons:** an app with two or more windows open shows how
  many (up to "9+") in the corner of its icon.
- **Drag from Start to pin:** drag an app from Start onto the bar to pin it;
  a mark shows where it will land among the pinned apps. Dragging an app that
  is already pinned moves it there.

### Fixed
- After a forced close and a restart of the bar, quitting it left Windows'
  *Automatically hide the taskbar* turned on. The user's own setting is now
  saved while the bar runs and always put back, also by `--restore`.

### Changed
- README: Iacobar is on the Microsoft Store; install instructions for both
  the Store and GitHub versions.
- Floating bar: when it is tucked away, a slim coloured line at the bottom of
  the screen replaces the large "show the bar" button. Click it or scroll up on
  it to bring the bar back.

## [0.2.0] - 2026-11-27

### Added
- Automatic updates from GitHub Releases: a dot on Start when a new version is
  out, and *Start → bar settings → Updates → Update now* downloads it,
  installs it and restarts the bar. Updates are signed and checked before
  installing.
- `scripts\release.ps1`, which builds the signed installer and `latest.json`.

### Changed
- The privacy section now mentions the update check, the only network access.

## [0.1.0] - 2026-11-27

First public release.

[Unreleased]: https://github.com/IacoM/iacobar/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/IacoM/iacobar/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/IacoM/iacobar/compare/0.1.0...v0.2.0
[0.1.0]: https://github.com/IacoM/iacobar/releases/tag/0.1.0
