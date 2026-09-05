use crate::sfl;
use crate::sfl::Column;
use crate::sfl::Column::FileName;
use crate::sfl::model::EntryInfo;
use crate::sfl::model::EntryType;
use jiff::{Timestamp, tz::TimeZone};
use std::fs::FileType;
use std::fs::symlink_metadata;
use std::{fs::DirEntry, path::Path};

pub fn show_files(path: &Path, sort_key: Option<Column>, cols: &[Column], show_hidden: bool, reverse: bool) -> anyhow::Result<Vec<EntryInfo>> {
    let user_timezone = TimeZone::system();
    let entries = std::fs::read_dir(path)?;
    let mut entries_data = Vec::new();
    for entry in entries.flatten() {
        let is_hidden = is_hidden(&entry);
        if is_hidden && !show_hidden {
            continue;
        }
        let Ok(metadata) = symlink_metadata(entry.path()) else {
            continue;
        };
        let mut entry_data = EntryInfo {
            file_name: {
                let file_name = entry.file_name();
                file_name.to_string_lossy().into_owned()
            },
            entry_type: {
                match entry.file_type() {
                    Ok(file_type) => entry_type(file_type),
                    Err(_) => EntryType::Unknown,
                }
            },
            symlink_target: {
                if [
                    EntryType::Symlink,
                    EntryType::SymlinkDir,
                    EntryType::SymlinkFile,
                ]
                .contains(&entry_type(entry.file_type()?))
                {
                    std::fs::read_link(entry.path()).ok()
                } else {
                    None
                }
            },
            is_hidden: is_hidden,
            is_broken: !entry.path().exists(),
            file_size: metadata.len(),
            create_time: metadata
                .created()
                .ok()
                .and_then(|ctime| Timestamp::try_from(ctime).ok())
                .map(|ctime| ctime.to_zoned(user_timezone.clone())),
            access_time: metadata
                .accessed()
                .ok()
                .and_then(|atime| Timestamp::try_from(atime).ok())
                .map(|atime| atime.to_zoned(user_timezone.clone())),
            modify_time: metadata
                .modified()
                .ok()
                .and_then(|mtime| Timestamp::try_from(mtime).ok())
                .map(|mtime| mtime.to_zoned(user_timezone.clone())),
            permissions: metadata.permissions(),
        };
        if let EntryType::Directory = entry_data.entry_type {
            entry_data.file_size = directory_size(&entry.path());
        }
        entries_data.push(entry_data);
    }
    entry_sort(&mut entries_data, sort_key, cols, reverse);
    Ok(entries_data)
}

fn entry_sort(entries_data: &mut [EntryInfo], key: Option<Column>, cols: &[Column], reverse: bool) {
    let sort_key = key.unwrap_or_else(|| cols.first().copied().unwrap_or(Column::FileName));
    entries_data.sort_by(|a, b| match sort_key {
        Column::FileName => a.file_name.cmp(&b.file_name),
        Column::EntryType => a.entry_type.to_string().cmp(&b.entry_type.to_string()),
        Column::FileSize => a.file_size.cmp(&b.file_size),
        Column::CreateTime => a.create_time.cmp(&b.create_time),
        Column::AccessTime => a.access_time.cmp(&b.access_time),
        Column::ModifyTime => a.modify_time.cmp(&b.modify_time),
        Column::Permissions => a.permissions.readonly().cmp(&b.permissions.readonly()),
        Column::IsHidden => a.is_hidden.cmp(&b.is_hidden),
    });
    if reverse {
        entries_data.reverse();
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

#[cfg(unix)]
fn entry_type(file_type: FileType) -> EntryType {
    use std::os::unix::fs::FileTypeExt;
    match file_type {
        ft if ft.is_file() => EntryType::File,
        ft if ft.is_dir() => EntryType::Directory,
        ft if ft.is_symlink() => EntryType::Symlink,
        ft if ft.is_fifo() => EntryType::Fifo,
        ft if ft.is_socket() => EntryType::Socket,
        _ => EntryType::Unknown,
    }
}

#[cfg(windows)]
fn entry_type(file_type: FileType) -> EntryType {
    use std::os::windows::fs::FileTypeExt;

    use crate::sfl::model::EntryType;
    match file_type {
        ft if ft.is_file() => EntryType::File,
        ft if ft.is_dir() => EntryType::Directory,
        ft if ft.is_symlink_file() => EntryType::SymlinkFile,
        ft if ft.is_symlink_dir() => EntryType::SymlinkDir,
        _ => EntryType::Unknown,
    }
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
        let hidden_by_win_attr = entry
            .metadata()
            .map_or(false, |m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0);
        let hidden_by_filename = entry
            .file_name()
            .to_str()
            .map_or(false, |f| f.starts_with('.'));
        hidden_by_win_attr || hidden_by_filename
    }
}
