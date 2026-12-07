# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

This changelog starts with 5.0.0, the first release with a frozen public API.

## [5.0.0] - 2026-12-07

5.0.0 freezes the library surface so other crates can expose zipcrawl types
directly. The crate no longer publishes types from `zip` or `regex`.

### Added

- `EntryReader`, returned by `ZipManager::open_file` and passed to
  `ZipManager::stream_file`. It implements `Read` and exposes the entry name,
  uncompressed size, and CRC.
- `ZipEntry::new(name, is_dir, size, crc)`. `ZipEntry` is now
  `#[non_exhaustive]`, so this constructor is the supported way to build one
  from another crate.
- `CompressionMethod`, with variants for Stored, Deflated, Deflate64, Bzip2,
  Aes, Zstd, Lzma, Xz, and Ppmd.
- Builder methods on `CompressOptions`: `new`, `with_level`,
  `with_max_file_size`, `with_overwrite`, and `with_method`.
- `ZipManager::path_name()` as the read-only accessor for the archive path.
- `-V` and `--version` support in the CLI.
- `[package.metadata.docs.rs]` configuration so docs.rs builds every feature.
- `#![warn(missing_docs)]` and documentation for the public API.

### Changed

- `ZipEntry` now derives `Debug`, `PartialEq`, and `Eq`; its `crc` field is
  documented as the CRC-32 stored in the entry header.
- `CompressOptions` is now `#[non_exhaustive]`. Its fields remain public for
  reading and mutation, but construction from another crate uses `default`,
  `new`, or the builder methods.
- `ZipCrawlError` is now `#[non_exhaustive]`. `ZipError` became a struct
  variant with a message and a boxed source, and `InvalidRegex` boxes its
  source too.
- The CLI feature explicitly enables `nerdfonts`, `exec`, and `full-zip`.
  `cli` remains the default, so `cargo install zipcrawl` still installs the
  complete binary.
- The minimum supported Rust version is 1.89.

### Removed

- The public `zip::read::ZipFile` return type from `ZipManager::open_file` and
  the `zip::read::ZipFile` callback argument from `ZipManager::stream_file`.
  Use `EntryReader` instead.
- `zip::CompressionMethod` from `CompressOptions::method`. Use zipcrawl's
  `CompressionMethod` instead.
- The public `From<ZipError>` conversion for `ZipCrawlError`.
- `regex::Error` from the public `ZipCrawlError::InvalidRegex` variant.

### Fixed

- `x` no longer fails with `BrokenPipe` when the child command exits without
  reading all of stdin.
- `-V` and `--version` print the version instead of the help text. They are
  only interpreted when they are the first argument, so flags after `--` still
  reach the child command.
- Updated `aes` and `pin-project-lite` past their yanked releases.

[5.0.0]: https://github.com/SirCesarium/zipcrawl/releases/tag/v5.0.0
