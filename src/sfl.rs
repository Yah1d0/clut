use std::{fs::{DirEntry, FileType, Permissions}, path::Path};
use jiff::{Timestamp, Zoned, tz::TimeZone};
use anyhow::Ok;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryType {
    File,
    Directory,
    Symlink,
    SymlinkDir,
    SymlinkFile,
    Fifo,
    Socket,
    Unknown
}

#[derive(Debug)]
pub struct EntryInfo {
    pub file_name: String,
    pub entry_type: EntryType,
    pub is_hidden: bool,
    pub file_size: u64,
    pub create_time: Zoned,
    pub access_time: Zoned,
    pub modify_time: Zoned,
    pub permissions: Permissions
}

pub fn show_files(path: &Path, show_hidden: bool) -> Result<Vec<EntryInfo>, SflError> {
    let user_timezone = TimeZone::system();
    let entries = std::fs::read_dir(path)?;
    let mut entries_data = Vec::new();
    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let entry_data = EntryInfo {
            file_name: entry.file_name().to_str()?.to_string(),
            entry_type: entry_type(entry.file_type()?),
            is_hidden: entry
                .file_name()
                .to_str()
                .map(|s| s.starts_with("."))
                .unwrap_or(false),
            file_size: metadata.len(),
            create_time: {
                let timestamp = Timestamp::try_from(metadata.created()?)?;
                Ok(timestamp.to_zoned(user_timezone))?
            },
            access_time: {
                let timestamp = Timestamp::try_from(metadata.accessed()?)?;
                Ok(timestamp.to_zoned(user_timezone))?
            },
            modify_time: {
                let timestamp = Timestamp::try_from(metadata.modified()?)?;
                Ok(timestamp.to_zoned(user_timezone))?
            },
            permissions: metadata.permissions()
        };
        entries_data.push(entry_data);
    }
    Ok(entries_data)
}

fn is_hidden(entry: &DirEntry) -> bool {
    #[cfg(unix)]
    {
        entry
            .file_name()
            .to_str()
            .map(|s| s.starts_with('.'))
            .unwrap_or(false)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x00000002;
        entry.metadata().unwrap().file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0
    }
}

#[cfg(unix)]
fn entry_type(file_type: FileType) -> EntryType {
    use std::os::unix::fs::FileTypeExt;
    match file_type {
        ft if ft.is_file() => EntryType::File,
        ft if ft.is_dir() => EntryType::Directory,
        ft if ft.is_symlink() => EntryType::Symlink,
        ft if ft.is_fifo() => EntryType::Fifo,
        ft if ft.is_socket() => EntryType::Socket,
        _ => EntryType::Unknown
    }
}

#[cfg(windows)]
fn entry_type(file_type: FileType) -> EntryType {
    use std::os::windows::fs::FileTypeExt;
    match file_type {
        ft if ft.is_file() => EntryType::File,
        ft if ft.is_dir() => EntryType::Directory,
        ft if ft.is_symlink_file() => EntryType::SymlinkFile,
        ft if ft.is_symlink_dir() => EntryType::SymlinkDir,
        _ => EntryType::Unknown
    }
}

pub fn show_files(path: &Path, show_hidden: bool) -> anyhow::Result<Vec<EntryInfo>> {
    
}
