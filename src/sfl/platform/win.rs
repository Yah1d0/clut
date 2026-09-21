use crate::sfl::platform::traits::{PlatformExt, PlatformTypeExt};
use clap::ValueEnum;
use owo_colors::OwoColorize;
use std::cmp::Ordering;
use std::fmt;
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
