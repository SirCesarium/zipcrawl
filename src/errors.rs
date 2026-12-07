//! Central error type shared by the library and the CLI.

use std::error::Error as StdError;
use std::io;
use thiserror::Error;
use zip::result::ZipError;

#[cfg(feature = "cli")]
use miette::Diagnostic;

/// Central error type for the zipcrawl library and CLI.
///
/// Integrates with `miette` for rich terminal error reporting when the `cli`
/// feature is enabled. The enum is `#[non_exhaustive]` because it contains
/// variants gated by Cargo features.
#[derive(Error, Debug)]
#[cfg_attr(feature = "cli", derive(Diagnostic))]
#[non_exhaustive]
pub enum ZipCrawlError {
    /// Error triggered by standard filesystem or pipe operations.
    #[error("Failed to open file at: {path}")]
    #[cfg_attr(
        feature = "cli",
        diagnostic(code(zipcrawl::io_error), help("Verify path and permissions."))
    )]
    IoError {
        /// Path or source description involved in the operation.
        path: String,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// Errors produced by the underlying ZIP implementation.
    #[error("ZIP archive error: {message}")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::zip_error)))]
    ZipError {
        /// Human-readable description of the ZIP error.
        message: String,
        /// Original ZIP error, boxed to keep the public API independent of `zip`.
        #[source]
        source: Box<dyn StdError + Send + Sync + 'static>,
    },

    /// Triggered when a provided search pattern is not a valid regular expression.
    #[cfg(feature = "cli")]
    #[error("Invalid regex pattern: {regex}")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::invalid_regex)))]
    InvalidRegex {
        /// Invalid regular expression pattern.
        regex: String,
        /// Original regex error, boxed to keep the public API independent of `regex`.
        #[source]
        source: Box<dyn StdError + Send + Sync + 'static>,
    },

    /// Errors occurring during the execution of an external command via the `x` command.
    #[cfg(feature = "exec")]
    #[allow(dead_code)]
    #[error("Command execution failed: {cmd}")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::exec_error)))]
    ExecutionError {
        /// Command that failed.
        cmd: String,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// Requested file was not found within the ZIP internal structure.
    #[error("File '{filename}' not found in archive")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::file_not_found)))]
    FileNotFound {
        /// Entry name that could not be located.
        filename: String,
    },

    /// Rejection of a file path that attempts to access parent directories via `..`.
    #[error("Invalid path detected (Traversal attempt): {path}")]
    #[cfg_attr(
        feature = "cli",
        diagnostic(
            code(zipcrawl::invalid_path),
            help("Paths cannot contain '..' components.")
        )
    )]
    InvalidPath {
        /// Rejected path.
        path: String,
    },

    /// Safety error when an archive entry appears to be a Zip Bomb.
    #[error("Potential Zip Bomb detected in '{filename}'")]
    #[cfg_attr(
        feature = "cli",
        diagnostic(
            code(zipcrawl::zip_bomb),
            help("The file exceeds size limits or has an abnormal compression ratio.")
        )
    )]
    ZipBombDetected {
        /// Entry that tripped the expansion limits.
        filename: String,
    },

    /// Invalid glob pattern provided for filtering file entries.
    #[cfg(feature = "cli")]
    #[error("Invalid glob pattern: {glob}")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::invalid_glob)))]
    InvalidGlob {
        /// Invalid glob pattern.
        glob: String,
    },

    /// File size exceeds the configured limit during compression.
    #[cfg(feature = "compress")]
    #[allow(dead_code)]
    #[error("File exceeds size limit: {actual} bytes, but the limit is {limit} bytes")]
    #[cfg_attr(
        feature = "cli",
        diagnostic(
            code(zipcrawl::size_limit),
            help("Increase the max_file_size in CompressOptions or split the file.")
        )
    )]
    SizeLimitExceeded {
        /// Configured maximum size in bytes.
        limit: u64,
        /// Actual size that exceeded the limit.
        actual: u64,
    },

    /// Failed to deserialize an entry from the archive.
    #[cfg(feature = "serde")]
    #[allow(dead_code)]
    #[error("Failed to parse '{file}': {details}")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::parse_error)))]
    ParseError {
        /// Entry that failed to deserialize.
        file: String,
        /// Parser error details.
        details: String,
    },

    /// Failed to serialize data for writing into the archive.
    #[cfg(all(feature = "compress", feature = "serde"))]
    #[allow(dead_code)]
    #[error("Failed to serialize '{file}': {details}")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::serialize_error)))]
    SerializeError {
        /// Entry that failed to serialize.
        file: String,
        /// Serializer error details.
        details: String,
    },

    /// I/O error during archive extraction.
    #[allow(dead_code)]
    #[error("Failed to extract entry '{entry}' to '{destination}': {source}")]
    #[cfg_attr(feature = "cli", diagnostic(code(zipcrawl::extract_error)))]
    ExtractError {
        /// Entry being extracted.
        entry: String,
        /// Destination path.
        destination: String,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },
}

impl ZipCrawlError {
    pub(crate) fn from_zip(source: ZipError) -> Self {
        Self::ZipError {
            message: source.to_string(),
            source: Box::new(source),
        }
    }
}
