use owo_colors::{OwoColorize, Rgb};
use crate::sfl::model::EntryInfo;

pub fn depth_color(depth: usize) -> Rgb {
	let max_fade = 4.0f32;
	let t = (depth as f32 / max_fade).min(1.0);
	let r = (0.0 + t * 50.0) as u8;
	let g = (220.0 - t * 150.0) as u8;
	let b = (240.0 - t * 120.0) as u8;
	Rgb(r, g, b)
}

pub fn build_tree_of_prefixes(einf: &EntryInfo) -> String {
	if einf.depth == 0 {
		return String::new();
	}
	let mut prefix = String::new();
	for (level, &has_next) in einf.ancestors_has_next.iter().enumerate().skip(1) {
		let color = depth_color(level);
		if has_next {
			prefix.push_str(&"┊   ".color(color).to_string());
		} else {
			prefix.push_str("    ");
		}
	}
	let current_color = depth_color(einf.depth);
	if einf.is_last {
		prefix.push_str(&"╰┄┄ ".color(current_color).to_string());
	} else {
		prefix.push_str(&"┊┄┄ ".color(current_color).to_string());
	}
	prefix
}