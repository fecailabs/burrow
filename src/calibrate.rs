use crate::request::{Probe, Target, probe};
use reqwest::Client;
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

fn token(seed: u64) -> String {
    let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut state = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut out = String::with_capacity(16);
    for _ in 0..16 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let index = (state >> 33) as usize % alphabet.len();
        out.push(alphabet[index] as char);
    }
    out
}

pub struct Fingerprints {
    marks: HashSet<(u16, u64, usize)>,
}

impl Fingerprints {
    pub fn empty() -> Self {
        Self {
            marks: HashSet::new(),
        }
    }

    pub fn is_wildcard(&self, p: &Probe) -> bool {
        self.marks.contains(&(p.status, p.length, p.words))
    }
}

pub async fn calibrate<F>(
    client: &Client,
    target: &Target,
    keywords: &[String],
    build: F,
) -> Fingerprints
where
    F: Fn(&[(String, String)]) -> String,
{
    let base = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut marks = HashSet::new();
    for i in 0..3 {
        let word = format!("{}zzz{}", token(base.wrapping_add(i)), i);
        let assignment: Vec<(String, String)> = if keywords.is_empty() {
            vec![("FUZZ".to_string(), word.clone())]
        } else {
            keywords
                .iter()
                .map(|keyword| (keyword.clone(), word.clone()))
                .collect()
        };
        let url = build(&assignment);
        if let Ok(p) = probe(client, target, &url, &assignment).await {
            marks.insert((p.status, p.length, p.words));
        }
    }
    Fingerprints { marks }
}
