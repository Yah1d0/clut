use jiff::Zoned;
use owo_colors::OwoColorize;

use crate::sfl::model::{Column, EntryInfo, EntryType};
use crate::sfl::platform::{PlatformExt, PlatformTypeExt};

pub fn format_file_size(size: u64, kibi: bool) -> String {
	let mut res = size as f64;
	let suffixes = if kibi {
		["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"]
	} else {
		["B", "KB", "MB", "GB", "TB", "PB", "EB"]
	};
	let divisor = if kibi { 1024.0 } else { 1000.0 };
	let mut i = 0;
	while res >= divisor && i < suffixes.len() - 1 {
		res /= divisor;
		i += 1;
	}
	if kibi {
		format!("{:.2}{}", res, suffixes[i])
	} else {
		format!("{:.0}{}", res, suffixes[i])
	}
}

pub fn format_datetime(datetime: Option<Zoned>, format: &str) -> String {
	datetime
		.map(|d| d.strftime(format).to_string())
		.unwrap_or_else(|| "N/A".to_string())
}

pub fn render_filename(einf: &EntryInfo) -> String {
	let name = einf.file_name.to_string_lossy();

	if einf.is_symlink() {
		let target = einf.symlink_target.as_ref().map(|t| t.to_string_lossy());
		return match (einf.is_broken, target) {
			(false, Some(t)) => format!("{} -> {}", name.cyan(), t.cyan()),
			(true, Some(t)) => format!("{} -> {} [broken]", name.red(), t.red().dimmed()),
			(false, None) => name.cyan().to_string(),
			(true, None) => format!("{} [broken]", name.red()),
		};
	}

	match &einf.entry_type {
		EntryType::Directory => name.blue().bold().to_string(),
		EntryType::File => name.white().to_string(),
		EntryType::Platform(pt) => pt.colorize(&name),
		_ => name.red().to_string(),
	}
}

pub fn render_cell(einf: &EntryInfo, col: &Column) -> String {
	match col {
		Column::FileName => render_filename(einf),
		Column::EntryType => einf.entry_type.to_string(),
		Column::FileSize => format_file_size(einf.file_size, false).green().to_string(),
		Column::CreateTime => format_datetime(einf.create_time.clone(), "%Y-%m-%d %H:%M:%S")
			.dimmed()
			.to_string(),
		Column::AccessTime => format_datetime(einf.access_time.clone(), "%Y-%m-%d %H:%M:%S")
			.dimmed()
			.to_string(),
		Column::ModifyTime => format_datetime(einf.modify_time.clone(), "%Y-%m-%d %H:%M:%S")
			.dimmed()
			.to_string(),
		Column::Platform(p_col) => einf.platform.render_cell(p_col),
	}
}