use std::fs::Permissions;
use jiff::Zoned;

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
    format!("{:.2}{}", res, suffixes[i])
}

pub fn format_datetime(datetime: Option<Zoned>, format: &str) -> String {
    datetime
        .map(|d| d.strftime(&format).to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

pub fn format_permissions(perms: &Permissions) -> String {
    if perms.readonly() {
        "readonly".to_string()
    } else {
        "full".to_string()
    }
}
