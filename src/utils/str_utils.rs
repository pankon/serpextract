pub struct FoundString {
    pub string: String,
    pub start: usize,
    pub end: usize,
}

pub fn find_substr_quoted_simple_with_quote(
    root: &str,
    needle: &str,
    base_idx: usize,
    quote: char,
) -> Option<FoundString> {
    let needle = needle.to_string() + quote.to_string().as_str();
    let start = root[base_idx..].find(&needle);
    if let Some(start) = start {
        let start = base_idx + start + needle.len();
        let mut chars = root[start..].chars();
        let len = root.len();
        let mut current = 0;
        let mut last_char = ' ';
        while current < len
            && let Some(current_char) = chars.next()
        {
            if current_char == quote && last_char != '\\' {
                break;
            }
            last_char = current_char;
            current += 1;
        }

        let mut found_str = root[start..start + current + 1].to_string();
        if found_str.ends_with(quote) {
            found_str = found_str[..found_str.len() - 1].to_string();
        }

        return Some(FoundString {
            string: found_str,
            start,
            end: start + current,
        });
    }

    None
}

pub fn find_substr_quoted_simple(root: &str, needle: &str) -> Option<FoundString> {
    if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, 0, '\'') {
        return Some(found);
    }

    if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, 0, '"') {
        return Some(found);
    }

    None
}

pub fn find_substr_quoted_simple_from_idx(
    root: &str,
    base_idx: usize,
    needle: &str,
) -> Option<FoundString> {
    if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, base_idx, '\'') {
        return Some(found);
    }

    if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, base_idx, '"') {
        return Some(found);
    }

    None
}

pub fn find_substr_quoted_simple_all_with_locs(
    root: &str,
    needle: &str,
) -> Option<Vec<FoundString>> {
    let mut current = 0;
    let len = root.len();
    let mut has_found = true;
    let mut found_strings = Vec::new();

    while current < len && has_found {
        has_found = false;
        if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, current + 1, '"') {
            has_found = true;
            current = found.end + 1;
            found_strings.push(found);
        }

        if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, current + 1, '\'') {
            has_found = true;
            current = found.end + 1;
            found_strings.push(found);
        }
    }

    if !found_strings.is_empty() {
        return Some(found_strings);
    }

    None
}

pub fn quote(str: String) -> String {
    "\"".to_string() + str.as_str() + "\""
}
