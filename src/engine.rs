use crate::calibrate::{Fingerprints, calibrate};
use crate::cli::Cli;
use crate::links;
use crate::output::{Format, Printer};
use crate::request::{Probe, Ratelimiter, Target, probe};
use crate::rules::Rules;
use crate::wordlist::{self, Assignment};
use anyhow::{Context, Result, anyhow, bail};
use futures::stream::{self, StreamExt};
use reqwest::{Client, Method, redirect::Policy};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

#[derive(Clone)]
enum Root {
    Template(String),
    Append(String),
}

struct Shared {
    client: Client,
    target: Target,
    rules: Arc<Rules>,
    printer: Arc<Printer>,
    ratelimiter: Arc<Ratelimiter>,
    candidates: Arc<Vec<Assignment>>,
    keywords: Vec<String>,
    threads: usize,
    recurse: bool,
    follow: bool,
    calibrate: bool,
    quiet: bool,
    extract: bool,
    links: Arc<Mutex<HashSet<String>>>,
}

pub async fn run(cli: &Cli) -> Result<()> {
    let targets = cli.all_targets();
    if targets.is_empty() {
        bail!("provide at least one target URL");
    }

    let color = !cli.no_color && std::env::var_os("NO_COLOR").is_none();
    let format = if cli.json {
        Format::Json
    } else if cli.csv {
        Format::Csv
    } else if cli.markdown {
        Format::Markdown
    } else {
        Format::Human
    };
    let printer = Arc::new(Printer::new(cli.output.as_deref(), format, color)?);
    let rules = Arc::new(Rules::from_cli(cli)?);

    let extensions = wordlist::extensions(&cli.extensions);
    let bindings = wordlist::bindings(&cli.wordlist, &extensions)?;
    let keywords: Vec<String> = bindings.iter().map(|b| b.keyword.clone()).collect();
    let candidates = Arc::new(wordlist::assignments(&bindings, cli.mode));
    if candidates.is_empty() {
        bail!("wordlist is empty");
    }

    let fuzz_elsewhere = cli.method.contains("FUZZ")
        || cli.data.as_deref().is_some_and(|d| d.contains("FUZZ"))
        || cli.cookie.as_deref().is_some_and(|c| c.contains("FUZZ"))
        || cli.headers.iter().any(|h| h.contains("FUZZ"));

    let shared = Arc::new(Shared {
        client: build_client(cli)?,
        target: build_target(cli, rules.needs_body() || cli.extract_links)?,
        rules,
        printer: printer.clone(),
        ratelimiter: Arc::new(Ratelimiter::new(cli.rate)),
        candidates,
        keywords,
        threads: cli.threads.max(1),
        recurse: cli.recurse,
        follow: cli.follow,
        calibrate: !cli.no_calibrate && !fuzz_elsewhere,
        quiet: cli.quiet,
        extract: cli.extract_links,
        links: Arc::new(Mutex::new(HashSet::new())),
    });

    let seen = Mutex::new(HashSet::new());
    for raw in &targets {
        let root = root_of(raw, fuzz_elsewhere)?;
        if !cli.quiet {
            eprintln!(
                "[*] fuzzing {} with {} candidates",
                raw,
                shared.candidates.len()
            );
        }
        scan_tree(&shared, root, cli.depth, &seen).await;
    }

    printer.finish()?;
    if !cli.quiet {
        eprintln!("[*] done: {} results", printer.found());
    }
    Ok(())
}

async fn scan_tree(
    shared: &Arc<Shared>,
    start: Root,
    max_depth: usize,
    seen: &Mutex<HashSet<String>>,
) {
    let mut level = vec![start];
    let mut depth = 0usize;
    while !level.is_empty() {
        let mut next = Vec::new();
        for root in &level {
            if depth > 0 && !shared.quiet {
                if let Root::Append(base) = root {
                    eprintln!("[*] scanning {base}");
                }
            }
            let children = scan_root(shared, root).await;
            if shared.recurse && depth < max_depth {
                let mut guard = seen.lock().await;
                for url in children {
                    let base = ensure_slash(&url);
                    if guard.insert(base.clone()) {
                        next.push(Root::Append(base));
                    }
                }
            }
        }
        if !shared.recurse {
            break;
        }
        level = next;
        depth += 1;
    }
}

async fn scan_root(shared: &Arc<Shared>, root: &Root) -> Vec<String> {
    let fingerprints = if shared.calibrate {
        let root = root.clone();
        Arc::new(
            calibrate(
                &shared.client,
                &shared.target,
                &shared.keywords,
                |assignment| build_url(&root, assignment),
            )
            .await,
        )
    } else {
        Arc::new(Fingerprints::empty())
    };

    let kids = Arc::new(Mutex::new(Vec::new()));
    let discovered = Arc::new(Mutex::new(Vec::new()));
    let candidates = shared.candidates.clone();
    stream::iter(candidates.iter().cloned())
        .for_each_concurrent(shared.threads, |assignment| {
            let shared = shared.clone();
            let root = root.clone();
            let fingerprints = fingerprints.clone();
            let kids = kids.clone();
            let discovered = discovered.clone();
            async move {
                shared.ratelimiter.wait().await;
                let url = build_url(&root, &assignment);
                let Ok(p) = probe(&shared.client, &shared.target, &url, &assignment).await else {
                    return;
                };
                if fingerprints.is_wildcard(&p) {
                    return;
                }
                if shared
                    .rules
                    .accepts(p.status, p.length, p.words, p.lines, &p.body)
                {
                    shared.printer.record(&p);
                    if shared.recurse && is_directory(&p, shared.follow) {
                        kids.lock().await.push(p.url.clone());
                    }
                    if shared.extract {
                        let found = links::extract(&p.body, &p.url);
                        if !found.is_empty() {
                            discovered.lock().await.extend(found);
                        }
                    }
                }
            }
        })
        .await;

    if shared.extract {
        let pending: Vec<String> = {
            let mut global = shared.links.lock().await;
            let mut local = discovered.lock().await;
            let mut out = Vec::new();
            for url in local.drain(..) {
                if global.insert(url.clone()) {
                    out.push(url);
                }
            }
            out
        };
        let kids = kids.clone();
        stream::iter(pending)
            .for_each_concurrent(shared.threads, |url| {
                let shared = shared.clone();
                let kids = kids.clone();
                async move {
                    shared.ratelimiter.wait().await;
                    let Ok(p) = probe(&shared.client, &shared.target, &url, &[]).await else {
                        return;
                    };
                    if shared
                        .rules
                        .accepts(p.status, p.length, p.words, p.lines, &p.body)
                    {
                        shared.printer.record(&p);
                        if shared.recurse && is_directory(&p, shared.follow) {
                            kids.lock().await.push(p.url.clone());
                        }
                    }
                }
            })
            .await;
    }

    let mut guard = kids.lock().await;
    guard.drain(..).collect()
}

fn is_directory(p: &Probe, follow: bool) -> bool {
    if !follow && matches!(p.status, 301 | 302 | 307 | 308) {
        if let Some(location) = &p.location {
            if location.trim_end_matches(['?', '#']).ends_with('/') {
                return true;
            }
        }
    }
    if (200..=299).contains(&p.status) {
        if let Some(segment) = p.url.trim_end_matches('/').rsplit('/').next() {
            if !segment.contains('.') {
                return true;
            }
        }
    }
    false
}

fn build_url(root: &Root, assignment: &[(String, String)]) -> String {
    match root {
        Root::Template(template) => {
            let mut url = template.clone();
            for (keyword, word) in assignment {
                if url.contains(keyword.as_str()) {
                    url = url.replace(keyword.as_str(), word);
                }
            }
            url
        }
        Root::Append(base) => format!("{base}{}", primary_word(assignment)),
    }
}

fn primary_word(assignment: &[(String, String)]) -> &str {
    assignment
        .iter()
        .find(|(keyword, _)| keyword == "FUZZ")
        .or_else(|| assignment.first())
        .map(|(_, word)| word.as_str())
        .unwrap_or("")
}

fn ensure_slash(url: &str) -> String {
    let trimmed = url.trim_end_matches('/');
    format!("{trimmed}/")
}

fn root_of(raw: &str, fuzz_elsewhere: bool) -> Result<Root> {
    let normalized = if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_string()
    } else {
        format!("http://{raw}")
    };
    if normalized.contains("FUZZ") || fuzz_elsewhere {
        Ok(Root::Template(normalized))
    } else {
        Ok(Root::Append(ensure_slash(&normalized)))
    }
}

fn build_client(cli: &Cli) -> Result<Client> {
    let redirect = if cli.follow {
        Policy::limited(10)
    } else {
        Policy::none()
    };
    let mut builder = Client::builder()
        .user_agent(cli.agent.clone())
        .timeout(Duration::from_secs(cli.timeout))
        .redirect(redirect)
        .pool_max_idle_per_host(cli.threads.max(1));
    if cli.insecure {
        builder = builder.danger_accept_invalid_certs(true);
    }
    if let Some(proxy) = &cli.proxy {
        builder = builder.proxy(reqwest::Proxy::all(proxy).context("invalid proxy")?);
    }
    builder.build().context("building http client")
}

fn build_target(cli: &Cli, keep_body: bool) -> Result<Target> {
    let method = if cli.method.contains("FUZZ") {
        cli.method.clone()
    } else {
        let upper = cli.method.to_uppercase();
        Method::from_bytes(upper.as_bytes())
            .map_err(|_| anyhow!("invalid http method: {}", cli.method))?;
        upper
    };
    let mut headers = Vec::new();
    for raw in &cli.headers {
        let (key, value) = raw
            .split_once(':')
            .ok_or_else(|| anyhow!("invalid header, expected 'Key: Value': {raw}"))?;
        headers.push((key.trim().to_string(), value.trim().to_string()));
    }
    Ok(Target {
        method,
        headers,
        cookie: cli.cookie.clone(),
        data: cli.data.clone(),
        retries: cli.retries,
        keep_body,
    })
}
