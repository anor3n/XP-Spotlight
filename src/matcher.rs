pub fn rank_text(query: &str, text: &str) -> Option<i32> {
    let lower = text.to_ascii_lowercase();
    let tokens = split_tokens(&lower);
    let acronym = tokens.iter().filter_map(|token| token.chars().next()).collect::<String>();

    if lower == query {
        Some(1000)
    } else if acronym == query {
        Some(960)
    } else if lower.starts_with(query) {
        Some(900)
    } else if tokens.iter().any(|token| token.starts_with(query)) {
        Some(860)
    } else if acronym.starts_with(query) {
        Some(820)
    } else if is_subsequence(query, &acronym) {
        Some(780)
    } else if lower.contains(query) {
        Some(720)
    } else if is_subsequence(query, &lower) {
        Some(680)
    } else {
        None
    }
}

fn split_tokens(text: &str) -> Vec<&str> {
    text.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect()
}

fn is_subsequence(query: &str, text: &str) -> bool {
    let mut chars = query.chars();
    let mut current = chars.next();
    if current.is_none() {
        return true;
    }

    for ch in text.chars() {
        if Some(ch) == current {
            current = chars.next();
            if current.is_none() {
                return true;
            }
        }
    }

    false
}
