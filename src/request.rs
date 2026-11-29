use anyhow::{Result, anyhow};
use reqwest::{Client, Method};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Clone, Debug)]
pub struct Probe {
    pub url: String,
    pub status: u16,
    pub length: u64,
    pub words: usize,
    pub lines: usize,
    pub location: Option<String>,
    pub body: String,
}

#[derive(Clone)]
pub struct Target {
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub cookie: Option<String>,
    pub data: Option<String>,
    pub retries: usize,
    pub keep_body: bool,
}

fn substitute(template: &str, assignment: &[(String, String)]) -> String {
    let mut text = template.to_string();
    for (keyword, word) in assignment {
        if text.contains(keyword.as_str()) {
            text = text.replace(keyword.as_str(), word);
        }
    }
    text
}

pub async fn probe(
    client: &Client,
    target: &Target,
    url: &str,
    assignment: &[(String, String)],
) -> Result<Probe> {
    let mut attempt = 0;
    loop {
        match send(client, target, url, assignment).await {
            Ok(p) => return Ok(p),
            Err(e) => {
                if attempt >= target.retries {
                    return Err(e);
                }
                attempt += 1;
                tokio::time::sleep(Duration::from_millis(150 * attempt as u64)).await;
            }
        }
    }
}

async fn send(
    client: &Client,
    target: &Target,
    url: &str,
    assignment: &[(String, String)],
) -> Result<Probe> {
    let method = Method::from_bytes(substitute(&target.method, assignment).as_bytes())
        .map_err(|_| anyhow!("invalid http method"))?;
    let mut req = client.request(method, url);
    for (key, value) in &target.headers {
        req = req.header(substitute(key, assignment), substitute(value, assignment));
    }
    if let Some(cookie) = &target.cookie {
        req = req.header(reqwest::header::COOKIE, substitute(cookie, assignment));
    }
    if let Some(body) = &target.data {
        req = req.body(substitute(body, assignment));
    }
    let response = req.send().await?;
    let status = response.status().as_u16();
    let location = response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let bytes = response.bytes().await?;
    let length = bytes.len() as u64;
    let text = String::from_utf8_lossy(&bytes);
    let words = text.split_whitespace().count();
    let lines = text.bytes().filter(|b| *b == b'\n').count();
    let body = if target.keep_body {
        text.into_owned()
    } else {
        String::new()
    };
    Ok(Probe {
        url: url.to_string(),
        status,
        length,
        words,
        lines,
        location,
        body,
    })
}

pub struct Ratelimiter {
    interval: Option<Duration>,
    next: Mutex<Instant>,
}

impl Ratelimiter {
    pub fn new(rate: usize) -> Self {
        let interval = if rate > 0 {
            Some(Duration::from_secs_f64(1.0 / rate as f64))
        } else {
            None
        };
        Self {
            interval,
            next: Mutex::new(Instant::now()),
        }
    }

    pub async fn wait(&self) {
        let Some(interval) = self.interval else {
            return;
        };
        let now = Instant::now();
        let delay = {
            let mut slot = self.next.lock().await;
            let at = (*slot).max(now);
            *slot = at + interval;
            at.saturating_duration_since(now)
        };
        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::substitute;

    #[test]
    fn substitutes_only_when_present() {
        let assignment = vec![
            ("FUZZ".to_string(), "secret".to_string()),
            ("FUZ2Z".to_string(), "two".to_string()),
        ];
        assert_eq!(
            substitute("user=FUZ2Z&pass=FUZZ", &assignment),
            "user=two&pass=secret"
        );
        assert_eq!(substitute("no placeholder", &assignment), "no placeholder");
    }
}
