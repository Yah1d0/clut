pub fn get_part(input: &str, diapason: &str, exclude: bool) -> Vec<String> {
    let tokens: Vec<&str> = input.lines().collect();
    let end_idx = tokens.len();
    let is_inclusive = diapason.contains("..=") || diapason.chars().last() == Some('i');
    let d_borders = diapason
        .split_once("..=")
        .or_else(|| diapason.split_once(".."))
        .or_else(|| diapason.split_once(":"))
        .or_else(|| diapason.split_once("-"))
        .or_else(|| diapason.split_once(";"))
        .or_else(|| diapason.split_once("_"));
    let (left, right) = d_borders.unwrap();
    let mut borders: (usize, usize) = (0usize, 0usize);
    borders.0 = left.parse().unwrap_or(0);
    borders.1 = if is_inclusive {
        right
            .chars()
            .filter(|&c| c.is_digit(10))
            .collect::<String>()
            .parse()
            .unwrap_or(end_idx)
            + 1
    } else {
        right
            .chars()
            .filter(|&c| c.is_digit(10))
            .collect::<String>()
            .parse()
            .unwrap_or(end_idx)
    };
    let res;
    if exclude {
        res = [&tokens[0..borders.0], &tokens[borders.1..end_idx]].concat();
    } else {
        res = tokens[borders.0..borders.1].to_owned();
    }
    res.into_iter().map(|s| String::from(s)).collect()
}
