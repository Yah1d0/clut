use std::path::Path;

mod gpr;
mod sfl;

fn main() {
    sfl::show_files(Path::new(r"D:\Code_projects\Rust projects\clut"), true);
    gpr::get_part(
        "123\n234\n345\n456\n567\n678\n789\n8910\n91011\n101112",
        "2..7",
        true,
    );
}
