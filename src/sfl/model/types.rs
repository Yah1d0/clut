use crate::sfl::platform::{PlatformType, PlatformTypeExt};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryType {
	File,
	Directory,
	Unknown,
	Platform(PlatformType),
}

impl EntryType {
	pub fn is_dir(&self) -> bool {
		match self {
			EntryType::Directory => true,
			EntryType::Platform(p) => p.is_dir(),
			_ => false,
		}
	}

	pub fn is_symlink(&self) -> bool {
		matches!(self, EntryType::Platform(p) if p.is_symlink())
	}
}

impl fmt::Display for EntryType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			EntryType::File => "file",
			EntryType::Directory => "directory",
			EntryType::Unknown => "unknown",
			EntryType::Platform(p) => &p.to_string(),
		};
		write!(f, "{s}")
	}
}
