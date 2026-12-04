use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

fn reference() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r#"(?i)(?:href|src)\s*=\s*["']([^"'#>]+)["']"#).unwrap())
}

fn origin_of(url: &str) -> Option<String> {
    let scheme = url.find("://")?;
    let after = scheme + 3;
    match url[after..].find('/') {
        Some(slash) => Some(url[..after + slash].to_string()),
        None => Some(url.to_string()),
    }
}

fn directory_of(url: &str) -> String {
    let trimmed = url.split(['?', '#']).next().unwrap_or(url);
    let scheme = trimmed.find("://").map(|i| i + 3).unwrap_or(0);
    match trimmed[scheme..].rfind('/') {
        Some(slash) => trimmed[..scheme + slash + 1].to_string(),
        None => format!("{trimmed}/"),
    }
}

fn resolve(link: &str, origin: &str, directory: &str) -> Option<String> {
    let link = link.split('#').next().unwrap_or(link).trim();
    if link.is_empty() {
        return None;
    }
    let candidate = if link.starts_with("http://") || link.starts_with("https://") {
        link.to_string()
    } else if let Some(rest) = link.strip_prefix("//") {
        let scheme = origin.split("://").next().unwrap_or("https");
        format!("{scheme}://{rest}")
    } else if link.starts_with('/') {
        format!("{origin}{link}")
    } else if link.starts_with("javascript:")
        || link.starts_with("mailto:")
        || link.starts_with("data:")
    {
        return None;
    } else {
        format!("{directory}{link}")
    };
    if candidate.starts_with(origin) {
        Some(candidate)
    } else {
        None
    }
}

pub fn extract(body: &str, base: &str) -> Vec<String> {
    let Some(origin) = origin_of(base) else {
        return Vec::new();
    };
    let directory = directory_of(base);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let mut push = |value: Option<String>| {
        if let Some(url) = value {
            if seen.insert(url.clone()) {
                out.push(url);
            }
        }
    };
    for capture in reference().captures_iter(body) {
        push(resolve(&capture[1], &origin, &directory));
    }
    for line in body.lines() {
        let line = line.trim();
        if let Some(path) = line
            .strip_prefix("Disallow:")
            .or_else(|| line.strip_prefix("Allow:"))
        {
            let path = path.trim();
            if path.starts_with('/') {
                push(resolve(path, &origin, &directory));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::extract;

    #[test]
    fn extracts_same_origin_links_and_robots() {
        let body = r#"<a href="/admin/panel">x</a><script src="https://other.com/a.js"></script>
<a href='about.html'>y</a>
Disallow: /secret/"#;
        let out = extract(body, "https://site.test/app/index.html");
        assert!(out.contains(&"https://site.test/admin/panel".to_string()));
        assert!(out.contains(&"https://site.test/app/about.html".to_string()));
        assert!(out.contains(&"https://site.test/secret/".to_string()));
        assert!(!out.iter().any(|u| u.contains("other.com")));
    }
}
