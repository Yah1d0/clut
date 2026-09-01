use std::fs::Permissions;
use jiff::Zoned;
use crate::sfl::model::{Column, EntryInfo, EntryType};

pub fn format_columns(einf: &EntryInfo, columns: &[Column]) -> String {
    let mut res = String::new();
    for column in columns {
        let col = match column {
            Column::FileName => einf.file_name.to_string(),
            Column::EntryType => format_entry_type(&einf.entry_type),
            Column::FileSize => format_file_size(einf.file_size, false),
            Column::CreateTime => format_datetime(einf.create_time.clone(), "%Y-%m-%d %H:%M:%S"),
            Column::AccessTime => format_datetime(einf.access_time.clone(), "%Y-%m-%d %H:%M:%S"),
            Column::ModifyTime => format_datetime(einf.modify_time.clone(), "%Y-%m-%d %H:%M:%S"),
            Column::Permissions => format_permissions(&einf.permissions),
            Column::IsHidden => String::from(""),
        };
        res.push_str(&col);
        res += "\t";
    }
    res
}

fn format_entry_type(entry_type: &EntryType) -> String {
    let res = match entry_type {
        EntryType::File => "file",
        EntryType::Directory => "directory",
        EntryType::Symlink => "symlink",
        EntryType::SymlinkDir => "symlink dir",
        EntryType::SymlinkFile => "symlink file",
        EntryType::Fifo => "FIFO",
        EntryType::Socket => "Socket",
        EntryType::Unknown => "Unknown",
    };
    res.to_string()
}

fn format_file_size(size: u64, kibi: bool) -> String {
    let mut res = size as f64;
    let suffixes = if kibi {
        ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"]
    } else {
        ["B", "KB", "MB", "GB", "TB", "PB", "EB"]
    };
    let divisor = if kibi { 1024.0 } else { 1000.0 };
    let mut i = 0;
    while res >= divisor && i < suffixes.len() {
        res /= divisor;
        i += 1;
    }
    format!("{:.2}{}", res, suffixes[i])
}

fn format_datetime(datetime: Option<Zoned>, format: &str) -> String {
    datetime
        .map(|d| d.strftime(&format).to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

fn format_permissions(perms: &Permissions) -> String {
    if perms.readonly() {
        "readonly".to_string()
    } else {
        "full".to_string()
    }
}
