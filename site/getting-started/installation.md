---
title: "Installation"
description: "Install the scidtopgn command from a release archive or with Cargo, or add the library to a Rust project."
permalink: getting-started/installation/index.html
eleventyNavigation:
    key: "Installation"
    parent: "Getting started"
    order: 1
---
## Release archives

Download an archive for your platform from [GitHub Releases](https://github.com/intermezzo-chess/scidtopgn/releases). Each release lists SHA-256 checksums in `SHA256SUMS`.

Each release has an archive for these platforms:

| Platform | Archive |
|----------|---------|
| Linux, x86-64 | `scidtopgn-vVERSION-x86_64-unknown-linux-gnu.tar.gz` |
| macOS, Apple silicon | `scidtopgn-vVERSION-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `scidtopgn-vVERSION-x86_64-apple-darwin.tar.gz` |
| Windows, x86-64 | `scidtopgn-vVERSION-x86_64-pc-windows-msvc.zip` |

Each archive holds the `scidtopgn` executable, the license, the licenses of the code compiled into it, and the README. To check an archive before unpacking it, compare its checksum with its line in `SHA256SUMS`, for example on Linux:

```bash
sha256sum --check --ignore-missing SHA256SUMS
```

On macOS, use `shasum -a 256 --check --ignore-missing SHA256SUMS`. Then put `scidtopgn`, or `scidtopgn.exe`, in a directory on your `PATH`.

## With Cargo

Or install from [crates.io](https://crates.io/crates/scidtopgn-cli) with Rust 1.97 or later:

```bash
cargo install scidtopgn-cli --locked
```

`--locked` uses the dependency versions the release was tested with. Without it, Cargo may pick newer dependencies that need a newer Rust.

The package is `scidtopgn-cli`, and the command it installs is `scidtopgn`. Check it with:

```bash
scidtopgn --version
```

## The library

To use the library in a Rust project, which needs Rust 1.97 or later, add the [`scidtopgn` crate](https://crates.io/crates/scidtopgn):

```bash
cargo add scidtopgn
```

The [Rust library quick start](/getting-started/library-quick-start/) continues from there. The minimum supported Rust version is the `rust-version` in the workspace's [`Cargo.toml`](https://github.com/intermezzo-chess/scidtopgn/blob/main/Cargo.toml), and [Compatibility from 1.0](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/RELEASING.md#compatibility-from-10) says when it may change.

## From source

To build the command from a checkout of the [repository](https://github.com/intermezzo-chess/scidtopgn):

```bash
cargo build              # debug
cargo build --release    # optimized
cargo test --workspace   # run the full suite
cargo run -p scidtopgn-cli -- /path/to/database  # run without installing
```

The optimized command is `target/release/scidtopgn`. [CONTRIBUTING.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/CONTRIBUTING.md) describes the rest of the development setup.
