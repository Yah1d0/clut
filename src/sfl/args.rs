use std::path::PathBuf;
use clap::Parser;
use crate::sfl::model::Column;

#[derive(Debug, Parser)]
pub struct SflArgs {
	#[arg(default_value = ".")]
	pub path: PathBuf,
	#[arg(short, long, default_value_t = false)]
	pub all: bool,
	#[arg(long, short, value_delimiter = ',', default_values = ["file-name", "entry-type", "file-size"])]
	pub columns: Vec<Column>,
	#[arg(long, short)]
	pub sort_by: Option<Column>,
	#[arg(long, short, default_value_t = false)]
	pub reverse: bool,
	#[arg(short = 'R', long, default_value_t = false)]
	pub recursive: bool,
	#[arg(short, long)]
	pub depth: Option<usize>,
	#[arg(short, long)]
	pub filter: Option<String>,
	#[arg(short = 'F', long = "inverted_filter", default_value_t = false)]
	pub inverted_filter: bool,
}