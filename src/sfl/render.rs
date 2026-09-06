use crate::sfl::{
    Column,
    collect::show_files,
    format::{format_datetime, format_file_size, format_permissions},
    model::{EntryInfo, EntryType},
};
use owo_colors::OwoColorize;
use std::io::Write;
use std::path::Path;
use tabwriter::TabWriter;

pub fn sfl_out(path: &Path, sort_key: Option<Column>, all: bool, cols: &[Column], reverse: bool, depth: usize) {
    let sfl_entries = show_files(path, sort_key, cols, all, reverse, depth);
    let entries = match sfl_entries {
        Ok(entry) => entry,
        Err(err) => {
            eprintln!("Error: {:#}", err);
            return;
        }
    };
    println!("{}", format_entries(&entries, cols));
}

pub fn render_row(einf: &EntryInfo, cols: &[Column]) -> String {
    let mut row = String::new();
    for column in cols {
        let col = match column {
            Column::FileName => {
                let name = &einf.file_name;
                match einf.entry_type {
                    EntryType::File => name.white().to_string(),
                    EntryType::Directory => name.blue().bold().to_string(),
                    EntryType::Symlink | EntryType::SymlinkDir | EntryType::SymlinkFile => {
                        let target = einf
                            .symlink_target
                            .as_ref()
                            .map(|target| target.to_string_lossy().into_owned());
                        match (einf.is_broken, target) {
                            (false, Some(t)) => format!("{} -> {}", name.cyan(), t.cyan()),
                            (true, Some(t)) => {
                                format!("{} -> {} [broken]", name.red(), t.red().dimmed())
                            }
                            (false, None) => format!("{}", name.cyan()),
                            (true, None) => format!("{} [broken/unreadable]", name.red()),
                        }
                    }
                    EntryType::Socket | EntryType::Fifo => name.yellow().to_string(),
                    EntryType::Unknown => name.red().to_string(),
                }
            }
            Column::EntryType => einf.entry_type.to_string(),
            Column::FileSize => format_file_size(einf.file_size, false).green().to_string(),
            Column::CreateTime => format_datetime(einf.create_time.clone(), "%Y-%m-%d %H:%M:%S")
                .dimmed()
                .to_string(),
            Column::AccessTime => format_datetime(einf.access_time.clone(), "%Y-%m-%d %H:%M:%S")
                .dimmed()
                .to_string(),
            Column::ModifyTime => format_datetime(einf.modify_time.clone(), "%Y-%m-%d %H:%M:%S")
                .dimmed()
                .to_string(),
            Column::Permissions => format_permissions(&einf.permissions).yellow().to_string(),
            Column::IsHidden => String::from(""),
        };
        row.push_str(&col);
        row += "\t";
    }
    row
}

pub fn render_header(cols: &[Column]) -> String {
    cols.iter()
        .map(|c| c.bright_black().bold().to_string())
        .collect::<Vec<_>>()
        .join("\t")
}

pub fn format_entries(entries: &[EntryInfo], cols: &[Column]) -> String {
    let mut tw = TabWriter::new(Vec::new()).ansi(true);
    let _ = writeln!(&mut tw, "{}", render_header(cols));
    for e in entries {
        writeln!(&mut tw, "{}", render_row(e, cols)).unwrap();
    }
    tw.flush().unwrap();
    String::from_utf8(tw.into_inner().unwrap()).unwrap()
}
