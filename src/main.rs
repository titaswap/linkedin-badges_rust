use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use colored::Colorize;
// Custom spoof_ua function is implemented at the bottom of this file
use reqwest::header::HeaderValue;

mod remove_duplicate_urls;
mod check_internet;
mod clean_up_text;
mod headers;

// Constants
const NUM_WORKERS: usize = 250;
const BATCH_SIZE: usize = 1000;
const MAX_RETRIES: usize = 100;
const OUT_CSV: &str = "linkedin_profile.csv";
const HTTP_SUCCESS: &str = "200";
const HTTP_NOT_FOUND: &str = "404";
const HTTP_TOO_MANY_REQUESTS: &str = "999";

fn main() {
    // Step 1: Remove duplicate URLs
    println!("{}", "🔍 Removing duplicate URLs...".bright_cyan());
    if let Err(e) = remove_duplicate_urls::remove_duplicate_urls() {
        eprintln!("Error removing duplicates: {}", e);
        return;
    }
    
    init_csv();

    // Load URLs
    let all_urls = fs::read_to_string("urls.txt").expect("Failed to read urls.txt");
    let urls: Vec<String> = all_urls.lines().map(str::to_string).collect();
    let total = urls.len();

    println!("{}", "🚀 Starting LinkedIn Scraper...".bright_cyan());
    println!("📊 Total URLs: {}\n", total.to_string().bright_yellow());

    // Initial concurrent run
    let mut failed_999 = run_round(&urls, total);

    // Retry rounds for 999-only
    for round in 1..=MAX_RETRIES {
        if failed_999.is_empty() {
            break;
        }
        println!(
            "\n🔄 Retry Round {}: {} URLs with 999 to retry\n",
            round,
            failed_999.len().to_string().bright_yellow()
        );
        failed_999 = run_round(&failed_999, failed_999.len());
    }

    println!(
        "\n\n{} All done! CSV saved to {}",
        "🎉".bright_green(),
        OUT_CSV.bright_yellow()
    );
}

fn run_round(urls: &[String], total: usize) -> Vec<String> {
    let (tx, rx) = mpsc::channel::<(String, String, String)>();

    // Spawn worker threads
    let chunk_size = (total + NUM_WORKERS - 1) / NUM_WORKERS;
    for chunk in urls.chunks(chunk_size) {
        let tx = tx.clone();
        let chunk = chunk.to_vec();
        thread::spawn(move || {
            let client = reqwest::blocking::Client::builder().build().ok();
            for url in chunk {
                let (row, status) = process_url(client.as_ref(), &url);
                let _ = tx.send((url.clone(), row, status));
            }
        });
    }
    drop(tx);

    // Collect results
    let mut buffer = Vec::new();
    let mut processed = 0;
    let mut last_pct = 0;
    let mut count_200 = 0;
    let mut count_404 = 0;
    let mut count_999 = 0;
    let mut still_failed = Vec::new();

    for _ in 0..total {
        if let Ok((url, row, status)) = rx.recv_timeout(Duration::from_secs(30)) {
            processed += 1;

            match status.as_str() {
                HTTP_TOO_MANY_REQUESTS => {
                    count_999 += 1;
                    still_failed.push(url.clone());
                }
                HTTP_NOT_FOUND => {
                    count_404 += 1;
                    buffer.push(row);
                }
                HTTP_SUCCESS => {
                    count_200 += 1;
                    buffer.push(row);
                }
                _ => {
                    buffer.push(row);
                }
            }

            // Flush buffer periodically
            if buffer.len() >= BATCH_SIZE {
                write_to_csv(&buffer);
                buffer.clear();
            }

            // Progress reporting
            let pct = processed * 100 / total;
            let vanity = url.rsplit('/').next().unwrap_or("unknown");
            let live = format!(
                "{}% | 200s: {} | 404s: {} | 999s: {}  |  [# {}/{}] | {}",
                pct.to_string().bright_blue(),
                count_200.to_string().bright_green(),
                count_404.to_string().bright_red(),
                count_999.to_string().bright_red(),
                processed.to_string().bright_cyan(),
                total.to_string().bright_yellow(),
                vanity.bright_magenta()
            );
            print!("\x1B[2K\r{}", live);
            io::stdout().flush().unwrap();

            // Milestone reporting
            if pct / 10 > last_pct {
                last_pct = pct / 10;
                println!();
                println!(
                    "{} Progress: {}0% — 200s: {} | 404s: {} | 999s: {}",
                    "📈".bright_blue(),
                    last_pct,
                    count_200,
                    count_404,
                    count_999
                );
            }
        } else {
            eprintln!("Warning: Received timeout or error from channel.");
        }
    }

    // Final flush
    if !buffer.is_empty() {
        write_to_csv(&buffer);
    }
    still_failed
}

fn process_url(client: Option<&reqwest::blocking::Client>, url: &str) -> (String, String) {
    use regex::Regex;
    use scraper::{Html, Selector};
    use check_internet::wait_for_internet_connection;
    use clean_up_text::clean_text;

    thread::sleep(Duration::from_millis(100));
    wait_for_internet_connection();

    let vanity = url.rsplit('/').next().unwrap_or("");
    let badge_url = format!(
        "https://badges.linkedin.com/profile?locale=en_US&badgetype=VERTICAL&badgetheme=light&uid=123456&version=v1&maxsize=medium&trk=profile-badge&vanityname={}",
        vanity
    );

    let mut status = "Error".to_string();
    let mut name = "Not Found".to_string();
    let mut headline = "Not Found".to_string();
    let mut person = "Not Found".to_string();
    let mut company = "Not Found".to_string();
    let mut comp_url = "Not Found".to_string();

    // Generate random user agent for each request
    let random_user_agent = spoof_ua();
    let user_agent_header = HeaderValue::from_str(&random_user_agent)
        .unwrap_or_else(|_| HeaderValue::from_static("Default User-Agent"));

    let mut request_headers = headers::request_headers();
    request_headers.insert("User-Agent", user_agent_header);

    if let Some(client) = client {
        if let Ok(resp) = client
            .get(&badge_url)
            .headers(request_headers)
            .send()
        {
            status = resp.status().as_u16().to_string();
            if let Ok(text) = resp.text() {
                if let Some(cap) = Regex::new(r"LIBadgeCallback\((.*)\)").unwrap().captures(&text) {
                    let html = cap[1]
                        .replace("\\\"", "\"")
                        .replace("\\n", "")
                        .replace("\\u0027", "'")
                        .replace("\\u002F", "/");
                    let doc = Html::parse_fragment(&html);

                    // Parse profile fields
                    if let Some(el) = doc.select(&Selector::parse(".profile-badge__content-profile-name a").unwrap()).next() {
                        name = clean_text(el.text().next().unwrap_or(""), true);
                    }
                    if let Some(el) = doc.select(&Selector::parse(".profile-badge__content-profile-headline").unwrap()).next() {
                        headline = clean_text(el.text().next().unwrap_or(""), false);
                    }
                    if let Some(el) = doc.select(&Selector::parse("a.profile-badge__content-profile-name-link").unwrap()).next() {
                        person = clean_text(el.value().attr("href").unwrap_or(""), false);
                    }
                    if let Some(el) = doc.select(&Selector::parse(".profile-badge__content-profile-company-school-info a").unwrap()).next() {
                        company = clean_text(el.text().next().unwrap_or(""), false);
                        comp_url = clean_text(el.value().attr("href").unwrap_or(""), false);
                        if comp_url.contains("/school/") {
                            company = "Not Found".into();
                            comp_url = "Not Found".into();
                        }
                    }
                }
            }
        }
    } else {
        status = "ClientError".to_string();
    }

    let row = format!(
        "\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\"",
        status,
        url,
        name.replace('"', "\"\""),
        headline.replace('"', "\"\""),
        person.replace('"', "\"\""),
        company.replace('"', "\"\""),
        comp_url.replace('"', "\"\"")
    );
    (row, status)
}

fn init_csv() {
    let headers = [
        "Status Code",
        "LinkedIn URL",
        "Name",
        "Headline",
        "Person LinkedIn URL",
        "Company Name",
        "Company LinkedIn URL",
    ];
    let header_line = headers.join(",");
    let bom = "\u{FEFF}";
    let path = Path::new(OUT_CSV);

    if !path.exists() {
        // Create new file with BOM and header
        let mut f = fs::File::create(path).expect("Failed to create CSV");
        write!(f, "{}{}\n", bom, header_line)
            .expect("Failed to write BOM+header");
    } else {
        // Check existing file
        let raw = fs::read_to_string(path).unwrap_or_default();
        let stripped = raw.trim_start_matches(bom).trim_start_matches('\n');
        let mut lines = stripped.lines();
        let first = lines.next().unwrap_or("");
        
        if first != header_line {
            // Rewrite file with correct header
            let rest = lines.collect::<Vec<_>>().join("\n");
            let mut f = fs::File::create(path).expect("Failed to rewrite CSV");
            if rest.is_empty() {
                write!(f, "{}{}\n", bom, header_line)
                    .expect("Failed to write BOM+header");
            } else {
                write!(f, "{}{}\n{}\n", bom, header_line, rest)
                    .expect("Failed to write BOM+header+data");
            }
        }
    }
}

fn write_to_csv(rows: &[String]) {
    let mut file = None;
    for attempt in 1..=10 {
        match OpenOptions::new().append(true).open(OUT_CSV) {
            Ok(f) => {
                file = Some(f);
                break;
            }
            Err(e) => {
                eprintln!(
                    "Warning: Failed to open {} (attempt {}): {}. Retrying in 1 second...",
                    OUT_CSV, attempt, e
                );
                thread::sleep(Duration::from_secs(1));
            }
        }
    }
    let mut f = file.expect("Failed to open CSV file after multiple attempts. Is it open in another program?");
    for row in rows {
        if let Err(e) = writeln!(f, "{}", row) {
            eprintln!("Error writing to CSV: {}", e);
        }
    }
}

fn spoof_ua() -> String {
    use rand::seq::SliceRandom;
    let user_agents = [
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:129.0) Gecko/20100101 Firefox/129.0",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:128.0) Gecko/20100101 Firefox/128.0",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36 Edg/126.0.0.0",
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36",
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Safari/605.1.15",
    ];
    let mut rng = rand::thread_rng();
    user_agents.choose(&mut rng).unwrap_or(&user_agents[0]).to_string()
}