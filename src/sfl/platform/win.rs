use crate::sfl::model::EntryType;
use crate::sfl::platform::traits::{PlatformExt, PlatformTypeExt};
use anyhow::anyhow;
use clap::ValueEnum;
use owo_colors::OwoColorize;
use std::cmp::Ordering;
use std::fs::{DirEntry, Metadata};
use std::os::windows::fs::{FileTypeExt, MetadataExt};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlatformType {
	SymlinkDir,
	SymlinkFile,
	Junction,
}

impl PlatformTypeExt for PlatformType {
	fn is_dir(&self) -> bool {
		matches!(self, PlatformType::SymlinkDir | PlatformType::Junction)
	}
	fn is_symlink(&self) -> bool {
		true
	}

	fn colorize(&self, name: &str) -> String {
		match self {
			PlatformType::Junction => name.magenta().bold().to_string(),
			PlatformType::SymlinkDir | PlatformType::SymlinkFile => name.cyan().to_string(),
		}
	}

	fn from_str(name: &str) -> anyhow::Result<Self> {
		match name {
			t if matches!(t, "symlink-file" | "sym-file" | "sfile") => Ok(PlatformType::SymlinkFile),
			t if matches!(t, "symlink-dir" | "sym_dir" | "sdir") => Ok(PlatformType::SymlinkDir),
			t if matches!(t, "Junction" | "junc") => Ok(PlatformType::Junction),
			_ => Err(anyhow!("Error: Unknown windows specific type."))
		}
	}
}

impl std::fmt::Display for PlatformType {
	#[cfg(windows)]
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let s = match self {
			PlatformType::SymlinkDir => "symlink dir",
			PlatformType::SymlinkFile => "symlink file",
			PlatformType::Junction => "Junction",
		};
		write!(f, "{s}")
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum PlatformColumn {
	FileAttributes,
}

impl std::fmt::Display for PlatformColumn {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let s = match self {
			PlatformColumn::FileAttributes => "File attributes",
		};
		write!(f, "{s}")
	}
}

impl FromStr for PlatformColumn {
	type Err = String;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.to_ascii_lowercase().as_str() {
			"file-attributes" | "attributes" | "attrs" => Ok(PlatformColumn::FileAttributes),
			_ => Err(format!("ERROR: Unknown Windows column - {s}")),
		}
	}
}

#[derive(Debug, Clone)]
pub struct PlatformData {
	pub attributes: u32,
}

impl PlatformExt for PlatformData {
	fn render_cell(&self, col: &PlatformColumn) -> String {
		match col {
			PlatformColumn::FileAttributes => format_attrs(self.attributes).yellow().to_string(),
		}
	}

	fn compare_cell(&self, other: &Self, col: &PlatformColumn) -> Ordering {
		match col {
			PlatformColumn::FileAttributes => self.attributes.cmp(&other.attributes),
		}
	}

	fn extract(entry: &DirEntry, metadata: &Metadata) -> (EntryType, PlatformData, bool) {
		const FILE_ATTRIBUTE_HIDDEN: u32 = 0x00000002;
		const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x00000400;
		let file_type = metadata.file_type();
		let attrs = metadata.file_attributes();
		let entry_type = match file_type {
			ft if ft.is_file() => EntryType::File,
			ft if ft.is_dir() => EntryType::Directory,
			ft if ft.is_symlink_file() => EntryType::Platform(PlatformType::SymlinkFile),
			ft if ft.is_symlink_dir() => EntryType::Platform(PlatformType::SymlinkDir),
			ft if ft.is_dir() && (attrs & FILE_ATTRIBUTE_REPARSE_POINT) != 0 => {
				EntryType::Platform(PlatformType::Junction)
			}
			_ => EntryType::Unknown,
		};
		let is_hidden_attr = (attrs & FILE_ATTRIBUTE_HIDDEN) != 0;
		let is_hidden_name = entry
			.file_name()
			.to_str()
			.map(|s| s.starts_with('.'))
			.unwrap_or(false);
		(
			entry_type,
			PlatformData { attributes: attrs },
			is_hidden_attr || is_hidden_name,
		)
	}
}

fn format_attrs(attrs: u32) -> String {
	const READONLY: u32 = 0x01;
	const HIDDEN: u32 = 0x02;
	const SYSTEM: u32 = 0x04;
	const ARCHIVE: u32 = 0x20;
	format!(
		"{}{}{}{}",
		if attrs & READONLY != 0 { 'R' } else { '-' },
		if attrs & HIDDEN != 0 { 'H' } else { '-' },
		if attrs & SYSTEM != 0 { 'S' } else { '-' },
		if attrs & ARCHIVE != 0 { 'A' } else { '-' },
	)
}
