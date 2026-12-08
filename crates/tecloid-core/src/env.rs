//! Environment variables read by the core.

/// Directory that replaces the real config and data directories
/// (see [`crate::storage::StoragePaths::resolve`]).
pub const DEV_DIR: &str = "TECLOID_DEV_DIR";
