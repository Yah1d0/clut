use anyhow::{anyhow};

use crate::sfl::{model::{EntryInfo, EntryType::{self, Platform}}, platform::{PlatformType, PlatformTypeExt}};
// use jiff::Timestamp;

pub struct EntryFilter {
	pub show_hidden: bool,
	pub pattern: Option<FilterPattern>,
}

pub enum FilterPattern {
	// 	Name(String),
	// 	Extension(String),
	FileType(EntryType),
	// 	Size(CmpOp, u64),
	// 	Ctime(CmpOp, Timestamp),
	// 	Atime(CmpOp, Timestamp),
	// 	Mtime(CmpOp, Timestamp),
	// 	Depth(CmpOp, usize),
	// 	Count(CmpOp, usize),
}

// pub enum CmpOp {
// 	Lt,
// 	Le,
// 	Ge,
// 	Gt,
// 	Eq,
// }

impl EntryFilter {
	pub fn new(show_hidden: bool, pattern: Option<FilterPattern>) -> Self {
		Self {
			show_hidden,
			pattern,
		}
	}

	pub fn keep(&self, entry: &EntryInfo) -> bool {
		if entry.is_hidden && !self.show_hidden {
			return false;
		}
		match &self.pattern {
			Some(p) => match p {
				FilterPattern::FileType(t) if t == &entry.entry_type => {
					return true;
				}
				_ => {
					return false;
				}
			},
			None => {
				return true;
			}
		}
	}

	pub fn need_recurse(&self, entry: &EntryInfo) -> bool {
		let banned = [".git", ".vscode"]; // TODO: Normal ban-list logic
		if !entry.is_dir() || (entry.is_hidden && !self.show_hidden) {
			return false;
		}
		let name: String = entry.file_name.to_string_lossy().into();
		if banned.contains(&name.as_ref()) {
			return false;
		}
		true
	}
}

pub fn parse_patterns(s: &str) -> anyhow::Result<FilterPattern> {
	if let Some(entry_type) = s.strip_prefix("type:") {
		return match entry_type {
			t if matches!(t, "f" | "file") => Ok(FilterPattern::FileType(EntryType::File)),
			t if matches!(t, "d" | "dir" | "directory") => {
				Ok(FilterPattern::FileType(EntryType::Directory))
			}
			other_t => Ok(FilterPattern::FileType(Platform(PlatformType::from_str(other_t)?)))
		};
	}
	Err(anyhow!("Not implemented"))
}
