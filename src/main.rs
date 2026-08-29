use std::path::Path;

use anyhow::Context;

mod gpr;
mod sfl;

fn main() {
    let path = Path::new(r"D:\Code_projects\Rust projects\clut");
    let entries = sfl::show_files(path, true)
        .with_context(|| format!("Couldn't read dir with path: {:?}", path))
        .unwrap();
    for entry in entries {
        println!("{}", entry.file_name);
    }
    gpr::get_part(
        "123\n234\n345\n456\n567\n678\n789\n8910\n91011\n101112",
        "2..7",
        true,
    );
}
