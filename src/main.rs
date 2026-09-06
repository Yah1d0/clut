mod gpr;
mod sfl;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "clut", version, about = "Command Line Utility Toolkit")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Sfl(sfl::SflArgs),
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Sfl(args) => {
            let max_depth = match (args.depth, args.recursive) {
                (Some(d), _) => d,
                (None, true) => usize::MAX,
                (None, false) => 1,
            };
            sfl::sfl_out(
                &args.path,
                args.sort_by,
                args.all,
                &args.columns,
                args.reverse,
                max_depth,
            );
        }
    }
}
