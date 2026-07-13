use rand::Rng;
use std::thread;
use std::time::Duration;

pub fn random_delay() {
    let ms = rand::thread_rng().gen_range(100..1000); // প্রয়োজন অনুযায়ী রেঞ্জ পরিবর্তন করুন
    thread::sleep(Duration::from_millis(ms));
}