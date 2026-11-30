# Changelog

All notable changes to this project are documented here.

## 0.3.0

- Added Extract ranges, Merge, Rotate, Compress and Protect as first-class operations.
- Added a separate `decrypt` command for password-protected PDFs.
- Rebuilt the GUI as a home screen with six task views and a restrained retro neon look.
- Added range syntax `1-3,5,7-` for page selection.
- Outputs now go next to the source file with descriptive names.
- Added unit tests for the range parser and integration tests for every CLI command.
- Added GitHub Actions for formatting, linting, testing and building.

## 0.2.0

- Added a graphical interface with drag and drop, a native file picker and inline progress.
- Added a command line interface with password support.

## 0.1.0

- First release. Split a PDF into one file per page.
