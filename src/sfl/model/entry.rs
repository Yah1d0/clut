#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum EntryType {
	File,
	Directory,
	Unknown,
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
	pub depth: usize,
	pub is_last: bool,
	pub ancestors_has_next: Vec<bool>,
}
