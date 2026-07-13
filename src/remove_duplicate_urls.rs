use csv::ReaderBuilder;
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write}; // Add `Write` here

pub fn remove_duplicate_urls() -> io::Result<()> {
    // Step 1: Read URLs from urls.txt
    let urls_txt_file = "urls.txt";
    let txt_urls: HashSet<String> = read_urls_from_txt(urls_txt_file)?;

    // Step 2: Read URLs from the CSV file (Column B)
    let csv_file = "linkedin_profile.csv";
    let csv_urls: HashSet<String> = read_urls_from_csv(csv_file)?;

    // Step 3: Separate duplicate and unique URLs
    let mut duplicate_count = 0;
    let mut unique_count = 0;

    for url in &txt_urls {
        // Use a reference to avoid moving `txt_urls`
        if csv_urls.contains(url) {
            duplicate_count += 1; // Count duplicates
        } else {
            unique_count += 1; // Count unique URLs
        }
    }

    // Step 4: Print counts of duplicates and unique URLs
    println!("ডুপ্লিকেট URL-এর সংখ্যা: {}", duplicate_count);
    println!("অনন্য URL-এর সংখ্যা: {}", unique_count);

    // Step 5: Overwrite urls.txt with only unique URLs
    let unique_urls: Vec<String> = txt_urls
        .into_iter()
        .filter(|url| !csv_urls.contains(url))
        .collect();
    write_urls_to_txt(urls_txt_file, &unique_urls)?;

    println!("\nসফলভাবে ডুপ্লিকেট URL-গুলো মুছে ফেলা হয়েছে এবং অনন্য URL-গুলো সংরক্ষণ করা হয়েছে।");
    Ok(())
}

// Function to read URLs from a text file
fn read_urls_from_txt(file_path: &str) -> io::Result<HashSet<String>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut urls = HashSet::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            urls.insert(trimmed.to_string());
        }
    }

    Ok(urls)
}

// Function to read URLs from a CSV file (Column B)
fn read_urls_from_csv(file_path: &str) -> io::Result<HashSet<String>> {
    let file = File::open(file_path)?;
    let mut reader = ReaderBuilder::new().has_headers(false).from_reader(file);

    let mut urls = HashSet::new();
    for result in reader.records() {
        let record = result?;
        if let Some(url) = record.get(1) {
            // Column B is index 1
            let trimmed = url.trim();
            if !trimmed.is_empty() {
                urls.insert(trimmed.to_string());
            }
        }
    }

    Ok(urls)
}

// Function to overwrite urls.txt with unique URLs
fn write_urls_to_txt(file_path: &str, unique_urls: &[String]) -> io::Result<()> {
    let mut file = File::create(file_path)?; // Overwrite the file
    for url in unique_urls {
        writeln!(file, "{}", url)?; // Write each unique URL to the file
    }
    Ok(())
}
