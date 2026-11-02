use crate::sfl::model::EntryType;
use crate::sfl::platform::traits::{PlatformExt, PlatformTypeExt};
use clap::ValueEnum;
use owo_colors::OwoColorize;
use std::cmp::Ordering;
use std::fmt;
use std::fs::{DirEntry, Metadata};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum PlatformType {
	Symlink,
	Fifo,
	Socket,
	BlockDevice,
	CharDevice,
}

impl PlatformTypeExt for PlatformType {
	fn is_dir(&self) -> bool {
		false
	}
	fn is_symlink(&self) -> bool {
		*self == PlatformType::Symlink
	}
	fn colorize(&self, name: &str) -> String {
		match self {
			PlatformType::Symlink => name.cyan().to_string(),
			PlatformType::Fifo => name.yellow().to_string(),
			PlatformType::Socket => name.magenta().bold().to_string(),
			PlatformType::BlockDevice | PlatformType::CharDevice => name.yellow().bold().to_string(),
		}
	}
	
	fn from_str(name: &str) -> anyhow::Result<Self> {
		match name {
			t if matches!(t, "symlink" | "sym") => Ok(PlatformType::Symlink),
			t if matches!(t, "fifo") => Ok(PlatformType::Fifo),
			t if matches!(t, "socket") => Ok(PlatformType::Socket),
			t if matches!(t, "block-device" | "block") => Ok(PlatformType::BlockDevice),
			t if matches!(t, "char-device" | "char") => Ok(PlatformType::CharDevice),
			_ => Err(anyhow!("Error: Unknown unix specific type."))
		}
	}
}

impl fmt::Display for PlatformType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			PlatformType::Symlink => "symlink",
			PlatformType::Fifo => "FIFO",
			PlatformType::Socket => "socket",
			PlatformType::BlockDevice => "block device",
			PlatformType::CharDevice => "char device",
		};
		write!(f, "{s}")
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum PlatformColumn {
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

impl fmt::Display for PlatformColumn {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			PlatformColumn::Permissions => "Permissions",
			PlatformColumn::UserID => "User id",
			PlatformColumn::GroupID => "Group id",
			PlatformColumn::DeviceID => "Device id",
			PlatformColumn::DeviceType => "Device type",
			PlatformColumn::LinksCount => "Links count",
			PlatformColumn::Blocks => "Blocks",
			PlatformColumn::BlockSize => "Block size",
			PlatformColumn::Inode => "Inode",
		};
		write!(f, "{s}")
	}
}

impl FromStr for PlatformColumn {
	type Err = String;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.to_ascii_lowercase().as_str() {
			"permissions" | "mode" => Ok(PlatformColumn::Permissions),
			"user-id" | "uid" => Ok(PlatformColumn::UserID),
			"group-id" | "gid" => Ok(PlatformColumn::GroupID),
			"device-id" | "dev" => Ok(PlatformColumn::DeviceID),
			"device-type" | "rdev" => Ok(PlatformColumn::DeviceType),
			"links-count" | "nlink" => Ok(PlatformColumn::LinksCount),
			"blocks" => Ok(PlatformColumn::Blocks),
			"block-size" | "blksize" => Ok(PlatformColumn::BlockSize),
			"inode" | "ino" => Ok(PlatformColumn::Inode),
			_ => Err(format!("ERROR: Unknown Unix column - {s}")),
		}
	}
}

#[derive(Debug, Clone)]
pub struct PlatformData {
	pub permissions: u32,
	pub user_id: u32,
	pub group_id: u32,
	pub device: u64,
	pub device_type: u64,
	pub links_count: u64,
	pub blocks: u64,
	pub block_size: u64,
	pub inode: u64,
}

impl PlatformExt for PlatformData {
	fn render_cell(&self, col: &PlatformColumn) -> String {
		match col {
			PlatformColumn::Permissions => format_mode(self.permissions).yellow().to_string(),
			PlatformColumn::UserID => self.user_id.to_string(),
			PlatformColumn::GroupID => self.group_id.to_string(),
			PlatformColumn::DeviceID => self.device.to_string(),
			PlatformColumn::DeviceType => self.device_type.to_string(),
			PlatformColumn::LinksCount => self.links_count.to_string(),
			PlatformColumn::Blocks => self.blocks.to_string(),
			PlatformColumn::BlockSize => self.block_size.to_string(),
			PlatformColumn::Inode => self.inode.dimmed().to_string(),
		}
	}

	fn compare_cell(&self, other: &Self, col: &PlatformColumn) -> Ordering {
		match col {
			PlatformColumn::Permissions => self.permissions.cmp(&other.permissions),
			PlatformColumn::UserID => self.user_id.cmp(&other.user_id),
			PlatformColumn::GroupID => self.group_id.cmp(&other.group_id),
			PlatformColumn::DeviceID => self.device.cmp(&other.device),
			PlatformColumn::DeviceType => self.device_type.cmp(&other.device_type),
			PlatformColumn::LinksCount => self.links_count.cmp(&other.links_count),
			PlatformColumn::Blocks => self.blocks.cmp(&other.blocks),
			PlatformColumn::BlockSize => self.block_size.cmp(&other.block_size),
			PlatformColumn::Inode => self.inode.cmp(&other.inode),
		}
	}

	fn extract(entry: &DirEntry, metadata: &Metadata) -> (EntryType, PlatformData, bool) {
		let file_type = metadata.file_type();
		let entry_type = match file_type {
			ft if ft.is_file() => EntryType::File,
			ft if ft.is_dir() => EntryType::Directory,
			ft if ft.is_symlink() => EntryType::Platform(PlatformType::Symlink),
			ft if ft.is_fifo() => EntryType::Platform(PlatformType::Fifo),
			ft if ft.is_socket() => EntryType::Platform(PlatformType::Socket),
			ft if ft.is_block_device() => EntryType::Platform(PlatformType::BlockDevice),
			ft if ft.is_char_device() => EntryType::Platform(PlatformType::CharDevice),
			_ => EntryType::Unknown,
		};
		let platform_data = PlatformData {
			permissions: metadata.permissions().mode(),
			user_id: metadata.uid(),
			group_id: metadata.gid(),
			device: metadata.dev(),
			device_type: metadata.rdev(),
			links_count: metadata.nlink(),
			blocks: metadata.blocks(),
			block_size: metadata.blksize(),
			inode: metadata.ino(),
		};
		let is_hidden = entry
			.file_name()
			.to_str()
			.map(|s| s.starts_with('.'))
			.unwrap_or(false);
		(entry_type, platform_data, is_hidden)
	}
}

fn format_mode(mode: u32) -> String {
	let rwx = |shift: u32| {
		format!(
			"{}{}{}",
			if (mode >> shift) & 4 != 0 { 'r' } else { '-' },
			if (mode >> shift) & 2 != 0 { 'w' } else { '-' },
			if (mode >> shift) & 1 != 0 { 'x' } else { '-' }
		)
	};
	format!("{}{}{}", rwx(6), rwx(3), rwx(0))
}
