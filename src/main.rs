use std::path::Path;

use anyhow::Context;

use crate::sfl::sfl_out;

mod gpr;
mod sfl;

fn main() {
    sfl_out(None, None);
    gpr::get_part(
        "123\n234\n345\n456\n567\n678\n789\n8910\n91011\n101112",
        "2..7",
        true,
    );
}
