use crate::sfl::{Column, sfl_out};
use clap::Parser;
use std::path::PathBuf;

mod gpr;
mod sfl;

#[derive(Debug, clap::Parser)]
#[command()]
pub struct SflArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    #[arg(short, long, default_value_t = false)]
    pub all: bool,
    #[arg(long, value_delimiter = ',', default_values = ["file-name", "entry-type", "file-size"])]
    pub columns: Vec<sfl::Column>,
}

fn main() {
    let args = SflArgs::parse();
    sfl_out(&args.path, args.all, args.columns);
}
