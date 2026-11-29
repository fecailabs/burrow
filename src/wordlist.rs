use anyhow::{Context, Result};
use clap::ValueEnum;
use std::path::Path;

const BUILTIN: &str = include_str!("wordlist.txt");

pub type Assignment = Vec<(String, String)>;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Mode {
    Clusterbomb,
    Pitchfork,
}

pub struct Binding {
    pub keyword: String,
    pub words: Vec<String>,
}

fn parse_spec(spec: &str) -> (String, String) {
    if let Some(index) = spec.rfind(':') {
        let path = &spec[..index];
        let keyword = &spec[index + 1..];
        if !path.is_empty()
            && !keyword.is_empty()
            && keyword.chars().all(|c| c.is_ascii_alphanumeric())
        {
            return (path.to_string(), keyword.to_string());
        }
    }
    (spec.to_string(), "FUZZ".to_string())
}

pub fn bindings(specs: &[String], extensions: &[String]) -> Result<Vec<Binding>> {
    if specs.is_empty() {
        let words = candidates(&load(None)?, extensions);
        return Ok(vec![Binding {
            keyword: "FUZZ".to_string(),
            words,
        }]);
    }
    let mut out = Vec::new();
    for spec in specs {
        let (path, keyword) = parse_spec(spec);
        let mut words = load(Some(Path::new(&path)))?;
        if keyword == "FUZZ" {
            words = candidates(&words, extensions);
        }
        out.push(Binding { keyword, words });
    }
    Ok(out)
}

pub fn assignments(bindings: &[Binding], mode: Mode) -> Vec<Assignment> {
    if bindings.len() == 1 {
        return bindings[0]
            .words
            .iter()
            .map(|word| vec![(bindings[0].keyword.clone(), word.clone())])
            .collect();
    }
    match mode {
        Mode::Pitchfork => {
            let length = bindings.iter().map(|b| b.words.len()).min().unwrap_or(0);
            (0..length)
                .map(|index| {
                    bindings
                        .iter()
                        .map(|b| (b.keyword.clone(), b.words[index].clone()))
                        .collect()
                })
                .collect()
        }
        Mode::Clusterbomb => {
            let mut combinations: Vec<Assignment> = vec![Vec::new()];
            for binding in bindings {
                let mut next = Vec::new();
                for prefix in &combinations {
                    for word in &binding.words {
                        let mut entry = prefix.clone();
                        entry.push((binding.keyword.clone(), word.clone()));
                        next.push(entry);
                    }
                }
                combinations = next;
            }
            combinations
        }
    }
}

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
    use super::{Binding, Mode, assignments, candidates, extensions, parse_spec};

    #[test]
    fn parses_wordlist_spec() {
        assert_eq!(
            parse_spec("list.txt:FUZZ"),
            ("list.txt".into(), "FUZZ".into())
        );
        assert_eq!(parse_spec("list.txt"), ("list.txt".into(), "FUZZ".into()));
        assert_eq!(
            parse_spec("dir/list.txt:W1"),
            ("dir/list.txt".into(), "W1".into())
        );
    }

    #[test]
    fn clusterbomb_is_cartesian() {
        let bindings = vec![
            Binding {
                keyword: "FUZZ".into(),
                words: vec!["a".into(), "b".into()],
            },
            Binding {
                keyword: "FUZ2Z".into(),
                words: vec!["1".into(), "2".into()],
            },
        ];
        assert_eq!(assignments(&bindings, Mode::Clusterbomb).len(), 4);
        assert_eq!(assignments(&bindings, Mode::Pitchfork).len(), 2);
    }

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
