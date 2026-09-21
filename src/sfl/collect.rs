use crate::sfl::Column;
use crate::sfl::model::EntryInfo;
use crate::sfl::model::EntryType;
use crate::sfl::platform::parse_entry;
use anyhow::Context;
use jiff::tz::TimeZone;
use std::fs::symlink_metadata;
use std::{fs::DirEntry, path::Path};

struct FileCollector<'a> {
	max_depth: usize,
	sort_key: Option<Column>,
	cols: &'a [Column],
	show_hidden: bool,
	reverse: bool,
	user_tz: TimeZone,
	ancestors: Vec<bool>,
	results: Vec<EntryInfo>,
}

impl<'a> FileCollector<'a> {
	fn collect_dir(&mut self, path: &Path, current_depth: usize) -> anyhow::Result<()> {
		let entries =
			std::fs::read_dir(path).with_context(|| format!("unable to read directory {:?}", path))?;
		let mut current_level = Vec::new();
		for entry in entries {
			let entry = match entry {
				Ok(entry) => entry,
				Err(err) => {
					eprintln!("Warning {err}");
					continue;
				}
			};
			let e_info = match parse_entry(&entry, current_depth, &self.user_tz) {
				Ok(e_info) => e_info,
				Err(err) => {
					eprintln!("Warning {err:#}");
					continue;
				}
			};
			if !e_info.is_hidden || self.show_hidden {
				current_level.push((entry, e_info));
			}
		}
		entry_sort_level(&mut current_level, self.sort_key, self.cols, self.reverse);
		let total = current_level.len();
		for (index, (entry, mut e_info)) in current_level.into_iter().enumerate() {
			let is_last = index == total - 1;
			e_info.is_last = is_last;
			e_info.ancestors_has_next = self.ancestors.clone();
			let is_dir = e_info.entry_type == EntryType::Directory;
			self.results.push(e_info);
			if is_dir && current_depth < self.max_depth - 1 {
				self.ancestors.push(!is_last);
				self.collect_dir(&entry.path(), current_depth + 1)?;
				self.ancestors.pop();
			}
		}
		Ok(())
	}
}

pub fn show_files(
	path: &Path,
	sort_key: Option<Column>,
	cols: &[Column],
	show_hidden: bool,
	reverse: bool,
	max_depth: usize,
) -> anyhow::Result<Vec<EntryInfo>> {
	let mut collector = FileCollector {
		max_depth,
		sort_key,
		cols,
		show_hidden,
		reverse,
		user_tz: TimeZone::system(),
		ancestors: Vec::new(),
		results: Vec::new(),
	};
	collector.collect_dir(path, 0)?;
	Ok(collector.results)
}

fn entry_sort_level(
	current_level: &mut Vec<(DirEntry, EntryInfo)>,
	key: Option<Column>,
	cols: &[Column],
	reverse: bool,
) {
	let sort_key = key.unwrap_or_else(|| cols.first().copied().unwrap_or(Column::FileName));
	current_level.sort_by(|(_, a_info), (_, b_info)| match sort_key {
		Column::FileName => a_info.file_name.cmp(&b_info.file_name),
		Column::EntryType => a_info.entry_type.cmp(&b_info.entry_type),
		Column::FileSize => a_info.file_size.cmp(&b_info.file_size),
		Column::CreateTime => a_info.create_time.cmp(&b_info.create_time),
		Column::AccessTime => a_info.access_time.cmp(&b_info.access_time),
		Column::ModifyTime => a_info.modify_time.cmp(&b_info.modify_time),
		Column::Permissions => a_info
			.permissions
			.readonly()
			.cmp(&b_info.permissions.readonly()),
	});
	if reverse {
		current_level.reverse();
	}
}

fn directory_size(path: &Path) -> u64 {
	let Ok(entries) = std::fs::read_dir(path) else {
		return 0;
	};
	let mut size = 0u64;
	for entry in entries.flatten() {
		let Ok(file_type) = entry.file_type() else {
			continue;
		};
		if file_type.is_dir() {
			size += directory_size(&entry.path());
		} else if file_type.is_file() {
			if let Ok(meta) = symlink_metadata(entry.path()) {
				size += meta.len()
			}
		}
	}
	size
}
