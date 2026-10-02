use clap::ValueEnum;
use clap::builder::PossibleValue;
use std::fmt;
use std::str::FromStr;

use crate::sfl::platform::PlatformColumn;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Column {
	FileName,
	EntryType,
	FileSize,
	CreateTime,
	AccessTime,
	ModifyTime,
	Platform(PlatformColumn),
}

impl fmt::Display for Column {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Column::FileName => write!(f, "File name"),
			Column::EntryType => write!(f, "Entry type"),
			Column::FileSize => write!(f, "File size"),
			Column::CreateTime => write!(f, "Create time"),
			Column::AccessTime => write!(f, "Access time"),
			Column::ModifyTime => write!(f, "Modify time"),
			Column::Platform(p) => write!(f, "{p}"),
		}
	}
}

impl FromStr for Column {
	type Err = String;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.to_ascii_lowercase().as_str() {
			"file-name" | "filename" => Ok(Column::FileName),
			"entry-type" | "type" => Ok(Column::EntryType),
			"file-size" | "size" => Ok(Column::FileSize),
			"create-time" | "created" => Ok(Column::CreateTime),
			"access-time" | "accessed" => Ok(Column::AccessTime),
			"modify-time" | "modified" => Ok(Column::ModifyTime),
			other => <PlatformColumn as FromStr>::from_str(other)
				.map(Column::Platform)
				.map_err(|_| format!("Unknown column: '{other}'")),
		}
	}
}

#[cfg(unix)]
static VARIANTS: &[Column] = &[
	Column::FileName,
	Column::EntryType,
	Column::FileSize,
	Column::CreateTime,
	Column::AccessTime,
	Column::ModifyTime,
	Column::Platform(PlatformColumn::Permissions),
	Column::Platform(PlatformColumn::UserID),
	Column::Platform(PlatformColumn::GroupID),
	Column::Platform(PlatformColumn::DeviceID),
	Column::Platform(PlatformColumn::DeviceType),
	Column::Platform(PlatformColumn::LinksCount),
	Column::Platform(PlatformColumn::Blocks),
	Column::Platform(PlatformColumn::BlockSize),
	Column::Platform(PlatformColumn::Inode),
];

#[cfg(windows)]
static VARIANTS: &[Column] = &[
	Column::FileName,
	Column::EntryType,
	Column::FileSize,
	Column::CreateTime,
	Column::AccessTime,
	Column::ModifyTime,
	Column::Platform(PlatformColumn::FileAttributes),
];

impl ValueEnum for Column {
	fn value_variants<'a>() -> &'a [Self] {
		VARIANTS
	}

	fn to_possible_value(&self) -> Option<PossibleValue> {
		match self {
			Column::FileName => Some(PossibleValue::new("file-name").help("Name of the file")),
			Column::EntryType => Some(PossibleValue::new("entry-type").help("Type of the file")),
			Column::FileSize => Some(PossibleValue::new("file-size").help("Size in bytes")),
			Column::CreateTime => Some(PossibleValue::new("create-time").help("Creation time")),
			Column::AccessTime => Some(PossibleValue::new("access-time").help("Last access time")),
			Column::ModifyTime => Some(PossibleValue::new("modify-time").help("Last modification time")),
			Column::Platform(p) => p.to_possible_value(),
		}
	}
}