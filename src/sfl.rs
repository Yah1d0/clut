use jiff::{Timestamp, Zoned, tz::TimeZone};
use std::{
    fs::{DirEntry, FileType, Permissions},
    path::Path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryType {
    File,
    Directory,
    Symlink,
    SymlinkDir,
    SymlinkFile,
    Fifo,
    Socket,
    Unknown,
}

#[derive(Debug)]
pub struct EntryInfo {
    pub file_name: String,
    pub entry_type: EntryType,
    pub is_hidden: bool,
    pub file_size: u64,
    pub create_time: Option<Zoned>,
    pub access_time: Option<Zoned>,
    pub modify_time: Option<Zoned>,
    pub permissions: Permissions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Column {
    FileName,
    EntryType,
    IsHidden,
    FileSize,
    CreateTime,
    AccessTime,
    ModifyTime,
    Permissions,
}

pub fn show_files(path: &Path, show_hidden: bool) -> anyhow::Result<Vec<EntryInfo>> {
    let user_timezone = TimeZone::system();
    let entries = std::fs::read_dir(path)?;
    let mut entries_data = Vec::new();
    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let entry_data = EntryInfo {
            file_name: entry
                .file_name()
                .to_str()
                .ok_or(anyhow::anyhow!("Invalid file name"))?
                .to_string(),
            entry_type: entry_type(entry.file_type()?),
            is_hidden: is_hidden(&entry),
            file_size: metadata.len(),
            create_time: Timestamp::try_from(metadata.created()?)
                .map(|ctime| ctime.to_zoned(user_timezone.clone()))
                .ok(),
            access_time: Timestamp::try_from(metadata.accessed()?)
                .map(|atime| atime.to_zoned(user_timezone.clone()))
                .ok(),
            modify_time: Timestamp::try_from(metadata.modified()?)
                .map(|mtime| mtime.to_zoned(user_timezone.clone()))
                .ok(),
            permissions: metadata.permissions(),
        };
        if !entry_data.is_hidden || entry_data.is_hidden && show_hidden {
            entries_data.push(entry_data);
        }
    }
    entries_data.sort_by(|a, b| a.file_name.cmp(&b.file_name));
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
        _ => EntryType::Unknown,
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
        _ => EntryType::Unknown,
    }
}

pub fn sfl_out(path: &Path, all: bool, columns: Vec<Column>) -> () {
    let sfl_entries = show_files(path, all);
    let entries = match sfl_entries {
        Ok(entry) => entry,
        Err(err) => {
            eprintln!("Error: {:#}", err);
            return;
        }
    };
    for entry in entries {
        println!("{}", entry.validate_columns(columns.clone()));
    }
}

impl EntryInfo {
    fn validate_columns(&self, columns: Vec<Column>) -> String {
        let mut res = String::new();
        for column in columns {
            let col = match column {
                Column::FileName => self.file_name.to_string(),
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
