use crate::sfl::model::EntryInfo;

pub struct EntryFilter {
	pub show_hidden: bool,
}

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
}
