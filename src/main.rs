use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

#[derive(Serialize)]
struct MostFrequent {
    name: String,
    count: u64,
}

#[derive(Serialize)]
struct Keyword {
    word: String,
    count: u64,
}

#[derive(Serialize)]
struct Summary {
    per_process: HashMap<String, u64>,
    per_hostname: HashMap<String, u64>,
    most_frequent_process: Option<MostFrequent>,
    most_frequent_hostname: Option<MostFrequent>,
    top_keywords: Vec<Keyword>,
    total_lines: u64,
    parsed_lines: u64,
    skipped_lines: u64,
}

fn main() -> io::Result<()> {
    // Input file path (from README: located in src)
    let log_path = Path::new("src/Mac_2k.log");

    let file = File::open(&log_path)?;
    let reader = io::BufReader::new(file);

    // Regex to capture: timestamp, hostname, process, optional pid, message
    let re = Regex::new(r"^([A-Z][a-z]{2}\s+\d{1,2}\s+\d{2}:\d{2}:\d{2})\s+(\S+)\s+([^\s\[]+)(?:\[(\d+)\])?:\s*(.*)$").unwrap();

    let mut per_process: HashMap<String, u64> = HashMap::new();
    let mut per_hostname: HashMap<String, u64> = HashMap::new();
    let mut keyword_counts: HashMap<String, u64> = HashMap::new();

    // small stopword list
    let stopwords = [
        "the", "and", "to", "of", "a", "in", "for", "is", "on", "with", "that", "this",
        "it", "as", "are", "was", "be", "by", "an", "or", "not", "from", "at",
    ];
    let stopwords: std::collections::HashSet<&str> = stopwords.iter().copied().collect();

    let mut total_lines: u64 = 0;
    let mut parsed_lines: u64 = 0;

    for line_res in reader.lines() {
        let line = line_res?;
        total_lines += 1;
        if let Some(caps) = re.captures(&line) {
            parsed_lines += 1;
            let _timestamp = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let hostname = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
            let process = caps.get(3).map(|m| m.as_str()).unwrap_or("").to_string();
            let _pid = caps.get(4).map(|m| m.as_str()).unwrap_or("");
            let message = caps.get(5).map(|m| m.as_str()).unwrap_or("");

            *per_hostname.entry(hostname).or_default() += 1;
            *per_process.entry(process.clone()).or_default() += 1;

            // tokenize message for keywords: split on non-alpha, lowercase
            for token in message
                .to_lowercase()
                .split(|c: char| !c.is_alphabetic())
            {
                if token.is_empty() {
                    continue;
                }
                if token.len() <= 2 {
                    continue;
                }
                if stopwords.contains(token) {
                    continue;
                }
                *keyword_counts.entry(token.to_string()).or_default() += 1;
            }
        } else {
            // skip lines that don't match
        }
    }

    // find most frequent process and hostname
    let most_frequent_process = per_process
        .iter()
        .max_by_key(|&(_, count)| count)
        .map(|(name, &count)| MostFrequent {
            name: name.clone(),
            count,
        });

    let most_frequent_hostname = per_hostname
        .iter()
        .max_by_key(|&(_, count)| count)
        .map(|(name, &count)| MostFrequent {
            name: name.clone(),
            count,
        });

    // top keywords (top 20)
    let mut kw_vec: Vec<(String, u64)> = keyword_counts.into_iter().collect();
    kw_vec.sort_by(|a, b| b.1.cmp(&a.1));
    let top_keywords: Vec<Keyword> = kw_vec
        .into_iter()
        .take(20)
        .map(|(w, c)| Keyword { word: w, count: c })
        .collect();

    let summary = Summary {
        per_process,
        per_hostname,
        most_frequent_process,
        most_frequent_hostname,
        top_keywords,
        total_lines,
        parsed_lines,
        skipped_lines: total_lines - parsed_lines,
    };

    // write summary.json
    let out_file = File::create("summary.json")?;
    serde_json::to_writer_pretty(out_file, &summary)?;

    println!("Wrote summary.json (lines: {}, parsed: {}, skipped: {})", total_lines, parsed_lines, summary.skipped_lines);

    Ok(())
}
