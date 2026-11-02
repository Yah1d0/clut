use std::{cmp::Ordering, fs::{DirEntry, Metadata}};
use crate::sfl::{model::EntryType, platform::{PlatformColumn, PlatformData}};

pub trait PlatformExt {
	fn render_cell(&self, col: &PlatformColumn) -> String;
	fn compare_cell(&self, other: &Self, col: &PlatformColumn) -> Ordering;
	fn extract(entry: &DirEntry, metadata: &Metadata) -> (EntryType, PlatformData, bool);
}

pub trait PlatformTypeExt {
	fn is_dir(&self) -> bool;
	fn is_symlink(&self) -> bool;
	fn colorize(&self, name: &str) -> String;
	fn from_str(name: &str) -> anyhow::Result<Self> where Self: Sized;
}
