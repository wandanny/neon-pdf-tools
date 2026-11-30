# Neon PDF Tools

A local PDF toolkit for people who want to get a job done without uploading documents anywhere. Split pages, extract ranges, merge files, rotate pages, compress and protect PDFs from one small Windows app or one command line tool.

![Home screen](docs/screenshots/home.png)

## What it does

| Operation | Result |
| --- | --- |
| Split pages | One PDF per page, named `report_page_1.pdf`, `report_page_2.pdf` and so on |
| Extract ranges | Selected pages in one PDF, named `report_pages_1-3,5.pdf` |
| Merge | PDFs concatenated in the order you choose, named `report_merged.pdf` |
| Rotate | An absolute 0, 90, 180 or 270 degree rotation on selected pages |
| Compress | Lossless stream recompression and removal of unused objects |
| Protect | AES-256 password protection with a single user password |
| Decrypt | Removes password protection when you supply the correct password |

Every output is written next to the source file. Nothing is uploaded, and the app keeps no history of your files.

## Quickstart

1. Download `neon-pdf-tools.exe` from the latest release.
2. Double-click it.
3. Pick an operation on the home screen.
4. Choose a PDF, set the options and select **Run**.

You can also drag a PDF onto the window. One file opens Split. Several files open Merge in drop order.

## GUI walkthrough

The home screen shows six cards in a two-column grid. Each card opens a focused task view with a Back button.

- **Split pages** reads the document, shows its page count and writes one file per page with a progress bar.
- **Extract ranges** takes a page expression such as `1-3,5,7-`. `7-` means page seven through the last page.
- **Merge** lets you add several PDFs and move them up or down before running.
- **Rotate** shows a page list with each page's current angle and applies an absolute angle to the pages you select.
- **Compress** reports the size before and after.
- **Protect** asks for a password once, with a Show button if you need to check what you typed.

After a run, the task view stays open with the result, an **Open folder** button and **Run again**. Errors appear inline. The **Reduce motion** checkbox stops the ambient sky animation.

![Task view](docs/screenshots/task.png)

## Command line

```
neon-pdf-tools-cli.exe <COMMAND> [OPTIONS]
```

| Command | Example |
| --- | --- |
| `split` | `neon-pdf-tools-cli split report.pdf` |
| `extract` | `neon-pdf-tools-cli extract report.pdf --pages 1-3,5` |
| `merge` | `neon-pdf-tools-cli merge a.pdf b.pdf c.pdf` |
| `rotate` | `neon-pdf-tools-cli rotate report.pdf --pages 1-2 --angle 90` |
| `compress` | `neon-pdf-tools-cli compress report.pdf` |
| `protect` | `neon-pdf-tools-cli protect report.pdf --password hunter2` |
| `decrypt` | `neon-pdf-tools-cli decrypt report_protected.pdf --password hunter2` |

Add `--password <password>` to `split`, `extract`, `rotate` or `compress` when the source PDF is encrypted. Add `--output <file>` to `merge` to choose the merged file path. Run `neon-pdf-tools-cli --help` for the full flag list.

## Build from source

You need a Rust toolchain and a linker. On Windows, the simplest path is the stable MSVC toolchain with Visual Studio Build Tools installed.

```bat
git clone https://github.com/wandanny/neon-pdf-tools.git
cd neon-pdf-tools
cargo build --release
cargo test --release
```

The release build writes `neon-pdf-tools.exe` and `neon-pdf-tools-cli.exe` into `target\release`. The repository also contains `build.bat` for a machine that uses the GNU toolchain and MinGW.

## Fonts and licenses

The interface bundles Orbitron, Rajdhani and Share Tech Mono. Their SIL Open Font License files are in `assets\fonts`. The project itself is MIT licensed, see `LICENSE`.
