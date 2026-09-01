use std::fs::Permissions;

use jiff::Zoned;
use owo_colors::OwoColorize;

use crate::sfl::model::{Column, EntryInfo, EntryType};

impl EntryInfo {
    fn validate_columns(&self, columns: Vec<Column>) -> String {
        let mut res = String::new();
        for column in columns {
            let col = match column {
                Column::FileName => self.file_name.to_string().on_green().to_string(),
                Column::EntryType => Self::validate_entry_type(&self.entry_type),
                Column::FileSize => Self::validate_file_size(self.file_size, false),
                Column::CreateTime => {
                    Self::validate_datetime(self.create_time.clone(), "%Y-%m-%d %H:%M:%S")
                }
                Column::AccessTime => {
                    Self::validate_datetime(self.access_time.clone(), "%Y-%m-%d %H:%M:%S")
                }
                Column::ModifyTime => {
                    Self::validate_datetime(self.modify_time.clone(), "%Y-%m-%d %H:%M:%S")
                }
                Column::Permissions => Self::validate_permissions(&self.permissions),
                _ => String::from(""),
            };
            res.push_str(&col);
            res += "\t";
        }
        res
    }

    fn validate_entry_type(entry_type: &EntryType) -> String {
        let res = match entry_type {
            EntryType::File => "file".on_white().to_string(),
            EntryType::Directory => "directory".on_green().to_string(),
            EntryType::Symlink => "symlink".on_blue().to_string(),
            EntryType::SymlinkDir => "symlink dir".on_bright_cyan().to_string(),
            EntryType::SymlinkFile => "symlink file".on_cyan().to_string(),
            EntryType::Fifo => "FIFO".on_yellow().to_string(),
            EntryType::Socket => "Socket".on_purple().to_string(),
            EntryType::Unknown => "Unknown".on_red().to_string(),
        };
        res
    }

    fn validate_file_size(size: u64, kibi: bool) -> String {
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

    fn validate_datetime(datetime: Option<Zoned>, format: &str) -> String {
        datetime
            .map(|d| d.strftime(&format).to_string())
            .unwrap_or_else(|| "N/A".to_string())
    }

    fn validate_permissions(perms: &Permissions) -> String {
        if perms.readonly() {
            "readonly".to_string()
        } else {
            "full".to_string()
        }
    }
}
