pub mod child;
pub mod clipboard;
pub mod deps;
pub mod humanize;
pub mod logger;
pub mod random;
pub mod scratch;

pub use clipboard::copy_to_clipboard;
pub use deps::{DependencyReport, DependencyStatus, dependency_report};
pub use humanize::{format_duration, format_file_size};
pub use logger::{init_daemon_logging, init_logging};
pub use random::random_hex;
pub use scratch::{
    create_private_dir, ensure_private_dir, is_private_dir, remove_scratch_dir_if_empty,
    scratch_path,
};

/// The entry one step after (`forward`) or before index `current`, wrapping
/// around.
pub fn cycle<T: Copy>(all: &[T], current: usize, forward: bool) -> T {
    let step = if forward { 1 } else { all.len() - 1 };
    all[(current + step) % all.len()]
}

/// `value` trimmed, or `None` when it is unset or blank.
pub fn non_blank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}
