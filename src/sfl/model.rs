use std::{fmt, fs::Permissions, path::PathBuf};

use jiff::Zoned;

#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryType {
	File,
	Directory,
	SymlinkDir,
	SymlinkFile,
	Unknown,
}

#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryType {
	File,
	Directory,
	Symlink,
	Fifo,
	Socket,
	BlockDevice,
	CharDevice,
	Unknown,
}

impl fmt::Display for EntryType {
	#[cfg(windows)]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			EntryType::File => "file",
			EntryType::Directory => "directory",
			EntryType::SymlinkDir => "symlink dir",
			EntryType::SymlinkFile => "symlink file",
			EntryType::Unknown => "unknown",
		};
		write!(f, "{s}")
	}

	#[cfg(unix)]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			EntryType::File => "file",
			EntryType::Directory => "directory",
			EntryType::Symlink => "symlink",
			EntryType::Fifo => "FIFO",
			EntryType::Socket => "socket",
			EntryType::BlockDevice => "block device",
			EntryType::CharDevice => "char device",
			EntryType::Unknown => "unknown",
		};
		write!(f, "{s}")
	}
}

#[derive(Debug)]
pub struct EntryInfo {
	pub file_name: String,
	pub entry_type: EntryType,
	pub symlink_target: Option<PathBuf>,
	pub is_hidden: bool,
	pub is_broken: bool,
	pub file_size: u64,
	pub create_time: Option<Zoned>,
	pub access_time: Option<Zoned>,
	pub modify_time: Option<Zoned>,
	pub permissions: Permissions,
	pub depth: usize,
	pub is_last: bool,
	pub ancestors_has_next: Vec<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Column {
	FileName,
	EntryType,
	IsHidden,
	FileSize,
	CreateTime,
	AccessTime,
	ModifyTime,
	Permissions,
}

impl fmt::Display for Column {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			Column::FileName => "File name",
			Column::EntryType => "Entry type",
			Column::IsHidden => "",
			Column::FileSize => "File size",
			Column::CreateTime => "Create time",
			Column::AccessTime => "Access time",
			Column::ModifyTime => "Modify time",
			Column::Permissions => "Permissions",
		};
		write!(f, "{s}")
	}
}
