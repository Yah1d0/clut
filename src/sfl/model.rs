use std::fs::Permissions;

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
