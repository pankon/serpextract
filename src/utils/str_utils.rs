pub fn find_substr_quoted_simple_with_quote(root: &str, needle: &str, quote: &str) -> Option<String> {
    let needle = needle.to_string() + quote;
    let start = root.find(&needle);
    if let Some(start) = start {
        let substr = &root[start + needle.len()..];
        let end = substr.find(quote);
        if let Some(end) = end {
            return Some(substr[..end].to_string());
        }
    }

    None
}

pub fn find_substr_quoted_simple(root: &str, needle: &str) -> Option<String> {
    if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, "'") {
        return Some(found);
    }

    if let Some(found) = find_substr_quoted_simple_with_quote(root, needle, "\"") {
        return Some(found);
    }

    None
}