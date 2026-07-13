use std::thread;
use std::time::Duration;

pub fn wait_for_internet_connection() {
    loop {
        if reqwest::blocking::get("https://www.google.com").is_ok() {
            break;
        }
        thread::sleep(Duration::from_secs(5));
    }
}
