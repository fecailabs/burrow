use anyhow::{Context, Result};
use std::path::Path;

const BUILTIN: &str = include_str!("wordlist.txt");

pub fn load(path: Option<&Path>) -> Result<Vec<String>> {
    let raw = match path {
        Some(p) => std::fs::read_to_string(p)
            .with_context(|| format!("reading wordlist {}", p.display()))?,
        None => BUILTIN.to_string(),
    };
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for line in raw.lines() {
        let word = line.trim();
        if word.is_empty() || word.starts_with('#') {
            continue;
        }
        if seen.insert(word.to_string()) {
            out.push(word.to_string());
        }
    }
    Ok(out)
}

pub fn candidates(words: &[String], extensions: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for word in words {
        if seen.insert(word.clone()) {
            out.push(word.clone());
        }
        for ext in extensions {
            let joined = format!("{word}{ext}");
            if seen.insert(joined.clone()) {
                out.push(joined);
            }
        }
    }
    out
}

pub fn extensions(spec: &Option<String>) -> Vec<String> {
    let Some(spec) = spec else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some(stripped) = part.strip_prefix('.') {
            out.push(format!(".{stripped}"));
        } else {
            out.push(format!(".{part}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{candidates, extensions};

    #[test]
    fn normalizes_extensions() {
        let exts = extensions(&Some("php,.html".to_string()));
        assert_eq!(exts, vec![".php".to_string(), ".html".to_string()]);
    }

    #[test]
    fn builds_candidate_variants() {
        let words = vec!["admin".to_string()];
        let exts = vec![".php".to_string()];
        let out = candidates(&words, &exts);
        assert_eq!(out, vec!["admin".to_string(), "admin.php".to_string()]);
    }
}
