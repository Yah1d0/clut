use crate::sfl::Column;
use crate::sfl::model::EntryInfo;
use crate::sfl::model::EntryType;
use jiff::{Timestamp, tz::TimeZone};
use std::fs::FileType;
use std::fs::symlink_metadata;
use std::{fs::DirEntry, path::Path};

pub fn parse_entry(entry: &DirEntry, depth: usize) -> Option<EntryInfo> {
    let user_timezone = TimeZone::system();
    let Ok(metadata) = symlink_metadata(entry.path()) else {
        return None;
    };
    let e_type = match entry.file_type() {
        Ok(file_type) => entry_type(file_type),
        Err(_) => EntryType::Unknown,
    };
    let is_symlink = matches!(
        e_type,
        EntryType::Symlink | EntryType::SymlinkDir | EntryType::SymlinkFile
    );
    Some(EntryInfo {
        file_name: entry.file_name().to_string_lossy().into_owned(),
        entry_type: e_type,
        symlink_target: if is_symlink {
            std::fs::read_link(entry.path()).ok()
        } else {
            None
        },
        is_hidden: is_hidden(entry),
        is_broken: is_symlink && !entry.path().exists(),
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
        depth,
    })
}

fn collect_dir(
    path: &Path,
    current_depth: usize,
    max_depth: usize,
    sort_key: Option<Column>,
    cols: &[Column],
    show_hidden: bool,
    reverse: bool,
    results: &mut Vec<EntryInfo>,
) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    let mut current_level = Vec::new();
    for entry in entries.flatten() {
        if let Some(e_info) = parse_entry(&entry, current_depth) {
            if !e_info.is_hidden || show_hidden {
                current_level.push((entry, e_info));
            }
        }
    }
    entry_sort_level(&mut current_level, sort_key, cols, reverse);
    for (entry, e_info) in current_level {
        let is_dir = e_info.entry_type == EntryType::Directory;
        results.push(e_info);
        if is_dir && current_depth < max_depth - 1 {
            collect_dir(
                &entry.path(),
                current_depth + 1,
                max_depth,
                sort_key,
                cols,
                show_hidden,
                reverse,
                results,
            );
        }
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
    let mut entries_data = Vec::new();
    collect_dir(
        path,
        0, // початкова глибина
        max_depth,
        sort_key,
        cols,
        show_hidden,
        reverse,
        &mut entries_data,
    );
    Ok(entries_data)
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
        Column::IsHidden => a_info.is_hidden.cmp(&b_info.is_hidden),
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
