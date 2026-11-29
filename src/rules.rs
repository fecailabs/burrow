use crate::cli::Cli;
use anyhow::{Context, Result};
use regex::Regex;
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct NumSet {
    all: bool,
    singles: HashSet<u64>,
    ranges: Vec<(u64, u64)>,
}

impl NumSet {
    pub fn parse(spec: &str) -> Result<Self> {
        let mut singles = HashSet::new();
        let mut ranges = Vec::new();
        let mut all = false;
        for part in spec.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if part.eq_ignore_ascii_case("all") {
                all = true;
                continue;
            }
            if let Some((lo, hi)) = part.split_once('-') {
                let lo: u64 = lo.trim().parse().context("invalid range bound")?;
                let hi: u64 = hi.trim().parse().context("invalid range bound")?;
                ranges.push((lo.min(hi), lo.max(hi)));
            } else {
                singles.insert(part.parse().context("invalid number")?);
            }
        }
        Ok(Self {
            all,
            singles,
            ranges,
        })
    }

    pub fn contains(&self, value: u64) -> bool {
        if self.all {
            return true;
        }
        if self.singles.contains(&value) {
            return true;
        }
        self.ranges
            .iter()
            .any(|(lo, hi)| value >= *lo && value <= *hi)
    }
}

#[derive(Debug)]
pub struct Rules {
    match_codes: Option<NumSet>,
    filter_codes: Option<NumSet>,
    match_size: Option<NumSet>,
    filter_size: Option<NumSet>,
    match_words: Option<NumSet>,
    filter_words: Option<NumSet>,
    match_lines: Option<NumSet>,
    filter_lines: Option<NumSet>,
    match_regex: Option<Regex>,
    filter_regex: Option<Regex>,
}

fn optional(spec: &Option<String>) -> Result<Option<NumSet>> {
    match spec {
        Some(s) => Ok(Some(NumSet::parse(s)?)),
        None => Ok(None),
    }
}

impl Rules {
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        let mut match_codes = optional(&cli.match_codes)?;
        let match_size = optional(&cli.match_size)?;
        let match_words = optional(&cli.match_words)?;
        let match_lines = optional(&cli.match_lines)?;
        let match_regex = match &cli.match_regex {
            Some(s) => Some(Regex::new(s).context("invalid match regex")?),
            None => None,
        };
        let filter_regex = match &cli.filter_regex {
            Some(s) => Some(Regex::new(s).context("invalid filter regex")?),
            None => None,
        };
        let no_matcher = match_codes.is_none()
            && match_size.is_none()
            && match_words.is_none()
            && match_lines.is_none()
            && match_regex.is_none();
        if no_matcher {
            match_codes = Some(NumSet::parse("200,204,301,302,307,308,401,403,405,500")?);
        }
        Ok(Self {
            match_codes,
            filter_codes: optional(&cli.filter_codes)?,
            match_size,
            filter_size: optional(&cli.filter_size)?,
            match_words,
            filter_words: optional(&cli.filter_words)?,
            match_lines,
            filter_lines: optional(&cli.filter_lines)?,
            match_regex,
            filter_regex,
        })
    }

    pub fn needs_body(&self) -> bool {
        self.match_regex.is_some() || self.filter_regex.is_some()
    }

    pub fn accepts(&self, status: u16, size: u64, words: usize, lines: usize, body: &str) -> bool {
        if let Some(s) = &self.match_codes {
            if !s.contains(status as u64) {
                return false;
            }
        }
        if let Some(s) = &self.match_size {
            if !s.contains(size) {
                return false;
            }
        }
        if let Some(s) = &self.match_words {
            if !s.contains(words as u64) {
                return false;
            }
        }
        if let Some(s) = &self.match_lines {
            if !s.contains(lines as u64) {
                return false;
            }
        }
        if let Some(r) = &self.match_regex {
            if !r.is_match(body) {
                return false;
            }
        }
        if let Some(s) = &self.filter_codes {
            if s.contains(status as u64) {
                return false;
            }
        }
        if let Some(s) = &self.filter_size {
            if s.contains(size) {
                return false;
            }
        }
        if let Some(s) = &self.filter_words {
            if s.contains(words as u64) {
                return false;
            }
        }
        if let Some(s) = &self.filter_lines {
            if s.contains(lines as u64) {
                return false;
            }
        }
        if let Some(r) = &self.filter_regex {
            if r.is_match(body) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::NumSet;

    #[test]
    fn parses_singles_ranges_and_all() {
        let set = NumSet::parse("200,301-399").unwrap();
        assert!(set.contains(200));
        assert!(set.contains(350));
        assert!(!set.contains(404));
        assert!(NumSet::parse("all").unwrap().contains(999));
    }
}
