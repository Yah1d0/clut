use std::{fs::DirEntry, os::windows::fs::MetadataExt, path::Path};

use anyhow::Ok;

pub struct EntryInfo {
    pub file_name: String,
    pub file_type: String,
    pub is_hidden: bool,
    pub file_size: u64,
}

pub fn show_files(path: &Path, show_hidden: bool) -> Result<Vec<FileInfo>, SflError> {
    let entries = std::fs::read_dir(path)?;
    let mut entries_data = Vec::new();
    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let entry_data = EntryInfo {
            file_name: entry.file_name().to_str()?.to_string(),
            file_type: entry.file_type(),
            is_hidden: entry
                .file_name()
                .to_str()
                .map(|s| s.starts_with("."))
                .unwrap_or(false),
            file_size: metadata.file_size(),
        };
        entries_data.push(entry_data);
    }
    Ok(entries_data)
}
