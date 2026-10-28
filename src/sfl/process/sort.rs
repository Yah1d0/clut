use std::cmp::Ordering;

use crate::sfl::{Column, model::EntryInfo, platform::PlatformExt};

pub struct EntryOrdering {
  pub key: Column,
  pub reverse: bool,
  pub dirs_first: bool,
}

impl EntryOrdering {
  pub fn new(key: Column, reverse: bool, dirs_first: bool) -> Self {
    Self {key, reverse, dirs_first}
  }

  pub fn sort(&self, entries: &mut [EntryInfo]) {
    entries.sort_by(|a, b| {
      if self.dirs_first && a.is_dir() != b.is_dir() {
        return if a.is_dir() {
          Ordering::Less
        } else {
          Ordering::Greater
        };
      }
      let cmp = match &self.key {
        Column::FileName => a.file_name.cmp(&b.file_name),
        Column::EntryType => a.entry_type.cmp(&b.entry_type),
        Column::FileSize => a.file_size.cmp(&b.file_size),
        Column::CreateTime => a.create_time.cmp(&b.create_time),
        Column::ModifyTime => a.modify_time.cmp(&b.modify_time),
        Column::AccessTime => a.access_time.cmp(&b.access_time),
        Column::Platform(p_col) => a.platform.compare_cell(&b.platform, p_col),
      };
      if cmp == Ordering::Equal {
        a.file_name.cmp(&b.file_name)
      } else {
        cmp
      }
    });
    if self.reverse {
      entries.reverse();
    }
  }
}