use std::path::Path;

use owo_colors::OwoColorize;

use crate::sfl::{Column, collect::show_files};

pub fn sfl_out(path: &Path, all: bool, columns: Vec<Column>) -> () {
    let sfl_entries = show_files(path, all);
    let entries = match sfl_entries {
        Ok(entry) => entry,
        Err(err) => {
            eprintln!("Error: {:#}", err.on_red());
            return;
        }
    };
    for entry in entries {
        println!("{}", entry.validate_columns(columns.clone()));
    }
}
