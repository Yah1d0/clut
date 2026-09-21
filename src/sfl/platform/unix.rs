use crate::sfl::platform::traits::{PlatformExt, PlatformTypeExt};
use clap::ValueEnum;
use owo_colors::OwoColorize;
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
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
		&self == PlatformType::Symlink
	}
}

impl fmt::Display for EntryType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
			EntryType::Symlink => "symlink",
			EntryType::Fifo => "FIFO",
			EntryType::Socket => "socket",
			EntryType::BlockDevice => "block device",
			EntryType::CharDevice => "char device",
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

impl fmt::Display for Column {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let s = match self {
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
