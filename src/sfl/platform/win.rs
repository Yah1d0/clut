use anyhow::Context;
use jiff::{Timestamp, Zoned, tz::TimeZone};
use std::{
	ffi::OsString,
	fs::{DirEntry, FileType, symlink_metadata},
	os::windows::fs::MetadataExt,
	path::PathBuf,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryType {
	File,
	Directory,
	SymlinkDir,
	SymlinkFile,
	Unknown,
}

impl std::fmt::Display for EntryType {
	#[cfg(windows)]
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let s = match self {
			EntryType::File => "file",
			EntryType::Directory => "directory",
			EntryType::SymlinkDir => "symlink dir",
			EntryType::SymlinkFile => "symlink file",
			EntryType::Unknown => "unknown",
		};
		write!(f, "{s}")
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum Column {
	FileName,
	EntryType,
	FileSize,
	CreateTime,
	AccessTime,
	ModifyTime,
	FileAttributes,
}

impl std::fmt::Display for Column {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let s = match self {
			Column::FileName => "File name",
			Column::EntryType => "Entry type",
			Column::FileSize => "File size",
			Column::CreateTime => "Create time",
			Column::AccessTime => "Access time",
			Column::ModifyTime => "Modify time",
			Column::FileAttributes => "File attributes",
		};
		write!(f, "{s}")
	}
}

#[derive(Debug)]
pub struct EntryInfo {
	pub file_name: OsString,
	pub entry_type: EntryType,
	pub symlink_target: Option<PathBuf>,
	pub is_hidden: bool,
	pub is_broken: bool,
	pub file_size: u64,
	pub create_time: Option<Zoned>,
	pub access_time: Option<Zoned>,
	pub modify_time: Option<Zoned>,
	pub attributes: u32,
	pub depth: usize,
	pub is_last: bool,
	pub ancestors_has_next: Vec<bool>,
}

pub fn parse_entry(entry: &DirEntry, depth: usize, tz: &TimeZone) -> anyhow::Result<EntryInfo> {
	let metadata = symlink_metadata(entry.path()).with_context(|| {
		format!(
			"Error: unable to read metadata from {:?} file",
			entry.path()
		)
	})?;
	let e_type = entry
		.file_type()
		.with_context(|| format!("Error: unable to determine {:?} file type", entry.path()))
		.map(entry_type)?;
	let is_symlink = matches!(e_type, EntryType::SymlinkDir | EntryType::SymlinkFile);
	Ok(EntryInfo {
		file_name: entry.file_name(),
		entry_type: e_type,
		symlink_target: if is_symlink {
			std::fs::read_link(entry.path()).ok()
		} else {
			None
		},
		is_hidden: is_hidden(entry),
		is_broken: is_symlink && !entry.path().exists(),
		file_size: metadata.len(),
		create_time: metadata
			.created()
			.ok()
			.and_then(|ctime| Timestamp::try_from(ctime).ok())
			.map(|ctime| ctime.to_zoned(tz.clone())),
		access_time: metadata
			.accessed()
			.ok()
			.and_then(|atime| Timestamp::try_from(atime).ok())
			.map(|atime| atime.to_zoned(tz.clone())),
		modify_time: metadata
			.modified()
			.ok()
			.and_then(|mtime| Timestamp::try_from(mtime).ok())
			.map(|mtime| mtime.to_zoned(tz.clone())),
		attributes: metadata.file_attributes(),
		depth: depth,
		is_last: false,
		ancestors_has_next: Vec::new(),
	})
}

fn entry_type(file_type: FileType) -> EntryType {
	use std::os::windows::fs::FileTypeExt;

	use crate::sfl::model::EntryType;
	match file_type {
		ft if ft.is_file() => EntryType::File,
		ft if ft.is_dir() => EntryType::Directory,
		ft if ft.is_symlink_file() => EntryType::SymlinkFile,
		ft if ft.is_symlink_dir() => EntryType::SymlinkDir,
		_ => EntryType::Unknown,
	}
}

fn is_hidden(entry: &DirEntry) -> bool {
	use std::os::windows::fs::MetadataExt;
	const FILE_ATTRIBUTE_HIDDEN: u32 = 0x00000002;
	let hidden_by_win_attr = entry
		.metadata()
		.map_or(false, |m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0);
	let hidden_by_filename = entry
		.file_name()
		.to_str()
		.map_or(false, |f| f.starts_with('.'));
	hidden_by_win_attr || hidden_by_filename
}
