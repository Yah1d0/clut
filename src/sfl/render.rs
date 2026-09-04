use crate::sfl::{
    Column,
    collect::show_files,
    format::{
        format_col, format_datetime, format_entry_type, format_file_size, format_permissions,
    },
    model::EntryInfo,
};
use std::io::Write;
use std::path::Path;
use tabwriter::TabWriter;

pub fn sfl_out(path: &Path, all: bool, cols: Vec<Column>) -> () {
    let sfl_entries = show_files(path, all);
    let entries = match sfl_entries {
        Ok(entry) => entry,
        Err(err) => {
            eprintln!("Error: {:#}", err);
            return;
        }
    };
    println!("{}", format_entries(&entries, &cols));
}

pub fn render_row(einf: &EntryInfo, cols: &[Column]) -> String {
    let mut row = String::new();
    for column in cols {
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
        row.push_str(&col);
        row += "\t";
    }
    row
}

pub fn render_header(cols: &[Column]) -> String {
    cols.iter()
        .map(|c| format_col(c))
        .collect::<Vec<_>>()
        .join("\t")
}

pub fn format_entries(entries: &[EntryInfo], cols: &[Column]) -> String {
    let mut tw = TabWriter::new(Vec::new());
    let _ = writeln!(&mut tw, "{}", render_header(cols));
    for e in entries {
        writeln!(&mut tw, "{}", render_row(e, cols)).unwrap();
    }
    tw.flush().unwrap();
    String::from_utf8(tw.into_inner().unwrap()).unwrap()
}
