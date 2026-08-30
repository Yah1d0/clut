use std::path::PathBuf;
use clap::{Parser};
use crate::sfl::sfl_out;

mod gpr;
mod sfl;

#[derive(Debug, clap::Parser)]
#[command()]
pub struct SflArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    #[arg(short, long, default_value_t = false)]
    pub all: bool,
    #[arg(long, value_delimiter = ',')]
    pub columns: Vec<sfl::Column>
}

fn main() {
    let args = SflArgs::parse();
    sfl_out(&args.path, args.all);
    gpr::get_part(
        "123\n234\n345\n456\n567\n678\n789\n8910\n91011\n101112",
        "2..7",
        true,
    );
}
