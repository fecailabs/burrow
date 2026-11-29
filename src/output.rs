use crate::request::Probe;
use anyhow::{Context, Result};
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, PartialEq)]
pub enum Format {
    Human,
    Json,
    Csv,
    Markdown,
}

#[derive(Serialize)]
pub struct Record {
    pub url: String,
    pub status: u16,
    pub length: u64,
    pub words: usize,
    pub lines: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect: Option<String>,
}

enum Sink {
    Stdout,
    File(Mutex<File>),
}

pub struct Printer {
    color: bool,
    format: Format,
    sink: Sink,
    records: Mutex<Vec<Record>>,
    found: AtomicUsize,
}

impl Printer {
    pub fn new(path: Option<&Path>, format: Format, color: bool) -> Result<Self> {
        let sink = match path {
            Some(p) => {
                let file = File::create(p)
                    .with_context(|| format!("creating output file {}", p.display()))?;
                Sink::File(Mutex::new(file))
            }
            None => Sink::Stdout,
        };
        let color = color && matches!(sink, Sink::Stdout);
        Ok(Self {
            color,
            format,
            sink,
            records: Mutex::new(Vec::new()),
            found: AtomicUsize::new(0),
        })
    }

    pub fn found(&self) -> usize {
        self.found.load(Ordering::Relaxed)
    }

    fn write_line(&self, line: &str) {
        match &self.sink {
            Sink::Stdout => {
                let mut out = std::io::stdout().lock();
                let _ = writeln!(out, "{line}");
            }
            Sink::File(file) => {
                let mut handle = file.lock().unwrap();
                let _ = writeln!(handle, "{line}");
            }
        }
    }

    pub fn record(&self, probe: &Probe) {
        self.found.fetch_add(1, Ordering::Relaxed);
        let record = Record {
            url: probe.url.clone(),
            status: probe.status,
            length: probe.length,
            words: probe.words,
            lines: probe.lines,
            redirect: probe.location.clone(),
        };
        if self.format == Format::Human {
            let line = self.format_human(&record);
            self.write_line(&line);
        } else {
            self.records.lock().unwrap().push(record);
        }
    }

    fn format_human(&self, record: &Record) -> String {
        let status = if self.color {
            match record.status {
                200..=299 => format!("\x1b[32m{}\x1b[0m", record.status),
                300..=399 => format!("\x1b[36m{}\x1b[0m", record.status),
                400..=499 => format!("\x1b[33m{}\x1b[0m", record.status),
                _ => format!("\x1b[31m{}\x1b[0m", record.status),
            }
        } else {
            record.status.to_string()
        };
        let meta = format!(
            "{:>8}B {:>5}w {:>5}l",
            record.length, record.words, record.lines
        );
        let meta = if self.color {
            format!("\x1b[90m{meta}\x1b[0m")
        } else {
            meta
        };
        let mut line = format!("{status}  {meta}  {}", record.url);
        if let Some(redirect) = &record.redirect {
            let arrow = format!(" -> {redirect}");
            if self.color {
                line.push_str(&format!("\x1b[90m{arrow}\x1b[0m"));
            } else {
                line.push_str(&arrow);
            }
        }
        line
    }

    pub fn finish(&self) -> Result<()> {
        match self.format {
            Format::Human => Ok(()),
            Format::Json => {
                let records = self.records.lock().unwrap();
                let text = serde_json::to_string_pretty(&*records).context("encoding json")?;
                self.write_line(&text);
                Ok(())
            }
            Format::Csv => {
                self.write_line("status,length,words,lines,url,redirect");
                let records = self.records.lock().unwrap();
                for record in records.iter() {
                    let line = format!(
                        "{},{},{},{},{},{}",
                        record.status,
                        record.length,
                        record.words,
                        record.lines,
                        csv_field(&record.url),
                        csv_field(record.redirect.as_deref().unwrap_or("")),
                    );
                    self.write_line(&line);
                }
                Ok(())
            }
            Format::Markdown => {
                self.write_line("| Status | Length | Words | Lines | URL |");
                self.write_line("|--------|--------|-------|-------|-----|");
                let records = self.records.lock().unwrap();
                for record in records.iter() {
                    let mut url = record.url.clone();
                    if let Some(redirect) = &record.redirect {
                        url.push_str(&format!(" → {redirect}"));
                    }
                    let line = format!(
                        "| {} | {} | {} | {} | {} |",
                        record.status,
                        record.length,
                        record.words,
                        record.lines,
                        url.replace('|', "\\|"),
                    );
                    self.write_line(&line);
                }
                Ok(())
            }
        }
    }
}

fn csv_field(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}
