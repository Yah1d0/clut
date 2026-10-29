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
	while ((res * 100.0).round() / 100.0) >= divisor && i < suffixes.len() - 1 {
		res /= divisor;
		i += 1;
	}
	format!("{:.2}", res)
		.trim_end_matches('0')
		.trim_end_matches('.')
		.to_string()
		+ suffixes[i]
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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn format_size_zero() {
		assert_eq!(format_file_size(0, false), "0B");
	}

	#[test]
	fn format_size_b() {
		assert_eq!(format_file_size(17, false), "17B");
		assert_eq!(format_file_size(926, true), "926B");
	}

	#[test]
	fn format_size_kb() {
		assert_eq!(format_file_size(1000, false), "1KB");
		assert_eq!(format_file_size(3260, false), "3.26KB");
	}

	#[test]
	fn format_size_kibi() {
		assert_eq!(format_file_size(1024, true), "1KiB");
		assert_eq!(format_file_size(3600, true), "3.52KiB");
	}

	#[test]
	fn format_size_byte_boundary() {
		assert_eq!(format_file_size(999, false), "999B");
		assert_eq!(format_file_size(1023, true), "1023B");
	}

	#[test]
	fn format_size_si_vs_kibi_at_1024() {
		assert_eq!(format_file_size(1024, false), "1.02KB");
		assert_eq!(format_file_size(1024, true), "1KiB");
	}

	#[test]
	fn format_size_mega() {
		assert_eq!(format_file_size(1_000_000, false), "1MB");
		assert_eq!(format_file_size(1_048_576, true), "1MiB");
	}

	#[test]
	fn format_size_max_u64() {
		assert_eq!(format_file_size(u64::MAX, false), "18.45EB");
	}

	#[test]
	fn format_size_rounds_to_ugly_kb() {
		assert_eq!(format_file_size(999_999, false), "1MB");
	}

	#[test]
	fn format_file_size_round_up() {
		assert_eq!(format_file_size(999999, false), "1MB")
	}

	#[test]
	fn format_datetime_none() {
		assert_eq!(format_datetime(None, "%Y"), "N/A");
	}
}
