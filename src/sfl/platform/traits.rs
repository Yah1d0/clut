use std::cmp::Ordering;
use crate::sfl::platform::{PlatformColumn, PlatformType};

pub trait PlatformExt {
	fn render_cell(&self, col: &PlatformColumn) -> String;
	fn compare_cell(&self, other: &Self, col: &PlatformColumn) -> Ordering;
}

pub trait PlatformTypeExt {
	fn is_dir(&self) -> bool;
	fn is_symlink(&self) -> bool;
}
