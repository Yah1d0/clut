use crate::sfl::model::EntryInfo;
use crate::sfl::platform::{PlatformData, PlatformExt};
use anyhow::Context;
use jiff::{Timestamp, tz::TimeZone};
use std::fs::{self, DirEntry, symlink_metadata};
use std::path::Path;

pub fn read_entry(entry: &DirEntry, depth: usize, tz: &TimeZone) -> anyhow::Result<EntryInfo> {
	let path = entry.path();
	let metadata = symlink_metadata(&path)
		.with_context(|| format!("ERROR: unable to read metadata from - {:?}", path))?;
	let (entry_type, platform, is_hidden) = PlatformData::extract(entry, &metadata);
	let is_symlink = entry_type.is_symlink();
	Ok(EntryInfo {
		file_name: entry.file_name(),
		entry_type,
		symlink_target: if is_symlink {
			fs::read_link(&path).ok()
		} else {
			None
		},
		is_hidden,
		is_broken: is_symlink && path.try_exists().map(|e| !e).unwrap_or(true),
		file_size: metadata.len(),
		create_time: metadata
			.created()
			.ok()
			.and_then(|t| Timestamp::try_from(t).ok())
			.map(|t| t.to_zoned(tz.clone())),
		access_time: metadata
			.accessed()
			.ok()
			.and_then(|t| Timestamp::try_from(t).ok())
			.map(|t| t.to_zoned(tz.clone())),
		modify_time: metadata
			.modified()
			.ok()
			.and_then(|t| Timestamp::try_from(t).ok())
			.map(|t| t.to_zoned(tz.clone())),
		depth,
		is_last: false,
		ancestors_has_next: Vec::new(),
		platform,
	})
}

pub fn read_dir_entries(
	path: &Path,
	depth: usize,
	tz: &TimeZone,
) -> anyhow::Result<Vec<EntryInfo>> {
	let read_dir =
		fs::read_dir(path).with_context(|| format!("ERROR: unable to read directory - {:?}", path))?;
	let mut results = Vec::new();
	for entry in read_dir {
		let entry = match entry {
			Ok(e) => e,
			Err(err) => {
				eprintln!("WARNING: failed reading entry in {:?} - {err}", path);
				continue;
			}
		};
		match read_entry(&entry, depth, tz) {
			Ok(info) => results.push(info),
			Err(err) => {
				eprintln!("WARNING {err:#}");
				continue;
			}
		}
	}
	Ok(results)
}
