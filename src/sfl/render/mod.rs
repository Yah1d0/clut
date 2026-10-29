mod branch;
mod columns;

use anyhow::Ok;
use owo_colors::OwoColorize;
use std::io::Write;
use std::path::Path;
use tabwriter::TabWriter;

use crate::sfl::model::{Column, EntryInfo};
use crate::sfl::process::{EntryFilter, EntryOrdering, parse_patterns};
use crate::sfl::tree::collect_tree;
use branch::build_tree_of_prefixes;
use columns::render_cell;

pub fn sfl_out(
	path: &Path,
	sort_key: Option<Column>,
	all: bool,
	cols: &[Column],
	reverse: bool,
	depth: usize,
	filter: Option<String>,
	inverted_filter: bool,
) -> anyhow::Result<()> {
	let filter = EntryFilter::new(all, filter.map(|p| parse_patterns(&p)).transpose()?);
	let key = sort_key.unwrap_or_else(|| cols.first().copied().unwrap_or(Column::FileName));
	let sorter = EntryOrdering::new(key, reverse, true);
	let entries = collect_tree(path, depth, filter, sorter)?;
	let s = format_entries(&entries, cols)?;
	print!("{s}");
	Ok(())
}

pub fn render_row(einf: &EntryInfo, cols: &[Column]) -> String {
	let mut row = String::new();
	for column in cols {
		let col_str = if *column == Column::FileName {
			let prefix = build_tree_of_prefixes(einf);
			let name = render_cell(einf, column);
			format!("{prefix}{name}")
		} else {
			render_cell(einf, column)
		};
		row.push_str(&col_str);
		row.push('\t');
	}
	row
}

pub fn render_header(cols: &[Column]) -> String {
	cols
		.iter()
		.map(|c| c.bright_black().bold().to_string())
		.collect::<Vec<_>>()
		.join("\t")
}

pub fn format_entries(entries: &[EntryInfo], cols: &[Column]) -> anyhow::Result<String> {
	let mut tw = TabWriter::new(Vec::new()).ansi(true);
	writeln!(&mut tw, "{}", render_header(cols))?;
	for e in entries {
		writeln!(&mut tw, "{}", render_row(e, cols))?;
	}
	tw.flush()?;
	Ok(String::from_utf8(tw.into_inner()?)?)
}
