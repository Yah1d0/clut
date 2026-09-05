mod gpr;
mod sfl;

use clap::Parser;
use std::path::PathBuf;


#[derive(Debug, clap::Parser)]
#[command()]
pub struct SflArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    #[arg(short, long, default_value_t = false)]
    pub all: bool,
    #[arg(long, short,
    value_delimiter = ',', default_values = ["file-name", "entry-type", "file-size"])]
    pub columns: Vec<sfl::Column>,
    #[arg(long, short)]
    pub sort_by: Option<sfl::Column>,
    #[arg(long, short, default_value_t = false)]
    pub reverse: bool
}

fn main() {
    let args = SflArgs::parse();
    sfl::sfl_out(&args.path, args.sort_by, args.all, &args.columns, args.reverse);
}
