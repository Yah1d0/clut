use anyhow::context;
use jiff::Zoned;
use std::fmt;
use std::fs::{DirEntry, FileType, FileTypeExt, MetadataExt, symlink_metadata};
use std::path::{Path, PathBuf, ffi::OsString};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum Column {
	FileName,
	EntryType,
	FileSize,
	ChangeTime,
	AccessTime,
	ModifyTime,
	Permissions,
	UserID,
	GroupID,
	DeviceID,
	DeviceType,
	LinksCount,
	Blocks,
	BlockSize,
	Inode,
}

impl fmt::Display for Column {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			Column::FileName => "File name",
			Column::EntryType => "Entry type",
			Column::FileSize => "File size",
			Column::ChangeTime => "Change time",
			Column::AccessTime => "Access time",
			Column::ModifyTime => "Modify time",
			Column::Permissions => "Permissions",
			Column::UserID => "User id",
			Column::GroupID => "Group id",
			Column::DeviceID => "Device id",
			Column::DeviceType => "Device type",
			Column::LinksCount => "Links count",
			Column::Blocks => "Blocks",
			Column::BlockSize => "Block size",
			Column::Inode => "Inode",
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
	pub change_time: Option<Zoned>,
	pub access_time: Option<Zoned>,
	pub modify_time: Option<Zoned>,
	pub permissions: u32,
	pub user_id: u32,
	pub group_id: u32,
	pub device: u64,
	pub device_type: u64,
	pub links_count: u64,
	pub blocks: u64,
	pub block_size: u64,
	pub inode: u64,
	pub depth: usize,
	pub is_last: bool,
	pub ancestors_has_next: Vec<bool>,
}

pub fn parse_entry(entry: &DirEntry, depth: usize, ts: &TimeZone) -> anyhow::Result<EntryInfo> {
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
	let is_symlink = e_type == EntryType::Symlink;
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
		change_time: Timestamp::from_second(metadata.ctime())
			.ok()
			.map(|ctime| ctime.to_zoned(tz.clone())),
		access_time: Timestamp::try_from(metadata.atime())
			.ok()
			.map(|atime| atime.to_zoned(tz.clone())),
		modify_time: Timestamp::try_from(metadata.mtime())
			.ok()
			.map(|mtime| mtime.to_zoned(tz.clone())),
		permissions: metadata.permissions().mode(),
		user_id: metadata.uid(),
		group_id: metadata.gid(),
		device: metadata.dev(),
		device_type: metadata.rdev(),
		links_count: metadata.nlink(),
		blocks: metadata.blocks(),
		block_size: metadata.blksize(),
		inode: metadata.ino(),
		depth: depth,
		is_last: false,
		ancestors_has_next: Vec::new(),
	})
}

fn entry_type(file_type: FileType) -> EntryType {
	use std::os::unix::fs::FileTypeExt;
	match file_type {
		ft if ft.is_file() => EntryType::File,
		ft if ft.is_dir() => EntryType::Directory,
		ft if ft.is_symlink() => EntryType::Symlink,
		ft if ft.is_fifo() => EntryType::Fifo,
		ft if ft.is_socket() => EntryType::Socket,
		ft if ft.is_block_device() => EntryType::BlockDevice,
		ft if ft.is_char_device() => EntryType::CharDevice,
		_ => EntryType::Unknown,
	}
}

fn is_hidden(entry: &DirEntry) -> bool {
	entry
		.file_name()
		.to_str()
		.map(|s| s.starts_with('.'))
		.unwrap_or(false)
}

fn format_mode(mode: u32) -> String {
	let rwx = |shift: u32| {
		format!(
			"{}{}{}",
			if (mode >> shift) & 4 != 0 {'r'} else {'-'}
			if (mode >> shift) & 2 != 0 {'w'} else {'-'}
			if (mode >> shift) & 1 != 0 {'x'} else {'-'}
		)
	};
	format!("{}{}{}", rwx(6), rwx(3), rwx(0))
}
