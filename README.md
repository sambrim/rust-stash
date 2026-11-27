# Rust stash

A lightweight, cross-platform Rust CLI tool that appends a `.zip` archive to the end of an image file (`.png`, `.jpg`, etc.). The resulting image opens normally in image viewers while remaining extractable with standard archive tools (`unzip`, 7-Zip, or renaming to `.zip`).
Should work with other compressed folders such as rar etc

TL;DR you can hide files inside images.

## Build & Run

```bash
cargo run --release
