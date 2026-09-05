use std::{fmt, fs::Permissions, path::PathBuf};

use jiff::Zoned;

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

impl fmt::Display for EntryType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            EntryType::File => "file",
            EntryType::Directory => "directory",
            EntryType::Symlink => "symlink",
            EntryType::SymlinkDir => "symlink dir",
            EntryType::SymlinkFile => "symlink file",
            EntryType::Fifo => "FIFO",
            EntryType::Socket => "Socket",
            EntryType::Unknown => "Unknown",
        };
        let _ = write!(f, "{s}");
        Ok(())
    }
}

#[derive(Debug)]
pub struct EntryInfo {
    pub file_name: String,
    pub entry_type: EntryType,
    pub symlink_target: Option<PathBuf>,
    pub is_hidden: bool,
    pub is_broken: bool,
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

impl fmt::Display for Column {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Column::FileName => "File name",
            Column::EntryType => "Entry type",
            Column::IsHidden => "",
            Column::FileSize => "File size",
            Column::CreateTime => "Create time",
            Column::AccessTime => "Access time",
            Column::ModifyTime => "Modify time",
            Column::Permissions => "Permissions",
        };
        let _ = write!(f, "{s}");
        Ok(())
    }
}
