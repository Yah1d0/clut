use std::path::Path;
use anyhow::Context;
use jiff::tz::TimeZone;
use crate::sfl::{
	fs::read_dir_entries,
	model::EntryInfo,
	process::{EntryFilter, EntryOrdering},
};

pub struct TreeExplorer {
	max_depth: usize,
	filter: EntryFilter,
	sorter: EntryOrdering,
	user_tz: TimeZone,
	ancestors: Vec<bool>,
	results: Vec<EntryInfo>,
}

impl TreeExplorer {
	pub fn new(max_depth: usize, filter: EntryFilter, sorter: EntryOrdering) -> Self {
		Self {
			max_depth,
			filter,
			sorter,
			user_tz: TimeZone::system(),
			ancestors: Vec::new(),
			results: Vec::new(),
		}
	}

	pub fn explore(&mut self, root: &Path) -> anyhow::Result<Vec<EntryInfo>> {
		self.explore_dir(root, 0)?;
		Ok(std::mem::take(&mut self.results))
	}

	fn explore_dir(&mut self, path: &Path, current_depth: usize) -> anyhow::Result<()> {
		let raw_entries = read_dir_entries(path, current_depth, &self.user_tz)
			.with_context(|| format!("failed reading directory {:?}", path))?;
		let mut entries: Vec<EntryInfo> = raw_entries
			.into_iter()
			.filter(|e| self.filter.keep(e))
			.collect();
		self.sorter.sort(&mut entries);
		let total = entries.len();
		for (index, mut entry) in entries.into_iter().enumerate() {
			let is_last = index == total - 1;
			entry.is_last = is_last;
			entry.ancestors_has_next = self.ancestors.clone();
			let need_recurse = self.filter.need_recurse(&entry) && current_depth < self.max_depth - 1;
			let sub_path = path.join(&entry.file_name);
			self.results.push(entry);
			if need_recurse {
				self.ancestors.push(!is_last);
				if let Err(err) = self.explore_dir(&sub_path, current_depth + 1) {
					eprintln!("Warning: failed reading {:?}: {err:#}", sub_path);
				}
				self.ancestors.pop();
			}
		}
		Ok(())
	}
}

pub fn collect_tree(
	path: &Path,
	max_depth: usize,
	filter: EntryFilter,
	sorter: EntryOrdering,
) -> anyhow::Result<Vec<EntryInfo>> {
	let mut explorer = TreeExplorer::new(max_depth, filter, sorter);
	explorer.explore(path)
}
