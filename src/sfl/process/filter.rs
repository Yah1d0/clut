use crate::sfl::model::{EntryInfo, EntryType};
use jiff::Timestamp;
use regex::Regex;

pub struct EntryFilter {
	pub show_hidden: bool,
	// pub pattern: Option<Vec<FilterPattern>>,
	// pub inverted: bool,
}

// pub enum FilterPattern {
// 	Name(String),
// 	Extension(String),
// 	FileType(EntryType),
// 	Size(CmpOp, u64),
// 	Ctime(CmpOp, Timestamp),
// 	Atime(CmpOp, Timestamp),
// 	Mtime(CmpOp, Timestamp),
// 	Depth(CmpOp, usize),
// 	Count(CmpOp, usize),
// }

// pub enum CmpOp {
// 	Lt,
// 	Le,
// 	Ge,
// 	Gt,
// 	Eq,
// }

impl EntryFilter {
	pub fn new(show_hidden: bool) -> Self {
		Self { show_hidden }
	}

	pub fn keep(&self, entry: &EntryInfo) -> bool {
		if entry.is_hidden && !self.show_hidden {
			return false;
		}
		true
	}

	pub fn need_recurse(&self, entry: &EntryInfo) -> bool {
		let banned = [".git", ".vscode"]; // TODO: Normal ban-list logic
		if !entry.is_dir() || !&self.keep(&entry) {
			return false;
		}
		let name: String = entry.file_name.to_string_lossy().into();
		if banned.contains(&name.as_ref()) {
			return false;
		}
		true
	}

	// fn parse_patterns(s: &str) -> anyhow::Result<Vec<FilterPattern>> {
	// 	let multiple_patterns = s.starts_with("[");
	// 	if (multiple_patterns) {
	// 		let res = Vec::new();
	// 		let patterns = s.split(",").collect::<Vec<_>>();
	// 	}
  //   match s {
  //     s if Regex::new(r"^(?:n:|name:)").unwrap().is_match(s) => 
  //   }
	// }
}
