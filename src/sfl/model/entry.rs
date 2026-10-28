use jiff::Zoned;
use std::ffi::OsString;
use std::path::PathBuf;
use crate::sfl::model::EntryType;
use crate::sfl::platform::PlatformData;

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
	pub depth: usize,
	pub is_last: bool,
	pub ancestors_has_next: Vec<bool>,
	pub platform: PlatformData,
}

impl EntryInfo {
	pub fn is_dir(&self) -> bool {
		self.entry_type.is_dir()
	}

	pub fn is_symlink(&self) -> bool {
		self.entry_type.is_symlink()
	}
}
