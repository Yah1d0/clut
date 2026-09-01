use std::path::Path;
use crate::sfl::{Column, collect::show_files, format::format_columns};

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
        println!("{}", format_columns(&entry, &columns));
    }
}
