use regex::Regex;
use serde_json::from_str;
use std::borrow::Cow;
use urlencoding::decode;

pub fn clean_text(text: &str, is_name: bool) -> String {
    // JSON-এস্কেপড ইউনিকোড ক্যারেক্টার ডিকোড করা
    let decoded_text =
        from_str::<String>(&format!("\"{}\"", text)).unwrap_or_else(|_| text.to_string());

    // "View profile" এবং তার পরের টেক্সট বাদ দেওয়া
    let unwanted_text = "View profile";
    let cleaned_text = match decoded_text.find(unwanted_text) {
        Some(index) => &decoded_text[..index],
        None => &decoded_text,
    };

    // HTML ট্যাগ অপসারণ
    let tag_re = Regex::new(r"</?[^>]+(>|$)").unwrap();
    // এস্কেপড স্ল্যাশ (\/) কে স্ল্যাশ (/) দিয়ে রিপ্লেস
    let slash_re = Regex::new(r"\\\/").unwrap();
    // ব্যাকস্ল্যাশ অপসারণ
    let backslash_re = Regex::new(r"\\").unwrap();
    // পাইপ (|) অপসারণ
    let pipe_re = Regex::new(r"\|").unwrap();
    // URL-এ কোয়েরি প্যারামিটার অপসারণ
    let query_re = Regex::new(r"\?[^ ]*").unwrap();
    // উদ্ধৃতি অপসারণ (একক, ডাবল, এবং টেক্সটের মাঝে উদ্ধৃতি)
    let quote_re = Regex::new(r#"'{1,}|"{1,}|''+|""+"#).unwrap();
    // উদ্ধৃতির মাঝে টেক্সট (যেমন, ''climate care'' বা \'climate care\') অপসারণ
    let quoted_text_re = Regex::new(r#"'[^']*'|\"[^\"]*\""#).unwrap();
    // নন-ব্রেকিং স্পেস এবং অন্যান্য অদৃশ্য ক্যারেক্টার অপসারণ
    let nbsp_re = Regex::new(r"[\u00A0\u200B\u200C\u200D\s]+").unwrap();

    let mut result = cleaned_text.to_string();
    // HTML ট্যাগ অপসারণ
    result = tag_re.replace_all(&result, "").to_string();
    // ব্যাকস্ল্যাশ অপসারণ
    result = backslash_re.replace_all(&result, "").to_string();
    // এস্কেপড স্ল্যাশ রিপ্লেস
    result = slash_re.replace_all(&result, "/").to_string();
    // পাইপ অপসারণ
    result = pipe_re.replace_all(&result, "").to_string();
    // কোয়েরি প্যারামিটার অপসারণ
    result = query_re.replace_all(&result, "").to_string();
    // উদ্ধৃতির মাঝে টেক্সট অপসারণ (যেমন, ''climate care'' → climate care)
    result = quoted_text_re
        .replace_all(&result, |caps: &regex::Captures| {
            caps[0].trim_matches(|c| c == '\'' || c == '"').to_string()
        })
        .to_string();
    // অবশিষ্ট উদ্ধৃতি অপসারণ
    result = quote_re.replace_all(&result, "").to_string();
    // নন-ব্রেকিং স্পেস এবং অন্যান্য অদৃশ্য ক্যারেক্টার অপসারণ
    result = nbsp_re.replace_all(&result, " ").to_string();

    // URL ডিকোডিং (কোম্পানি URL-এর জন্য)
    if !is_name && result.starts_with("https://") {
        result = decode(&result.clone())
            .unwrap_or(Cow::Owned(result))
            .to_string();
        // URL ডিকোডিংয়ের পরে আবার নন-ব্রেকিং স্পেস এবং উদ্ধৃতি অপসারণ
        result = nbsp_re.replace_all(&result, "").to_string();
        result = quote_re.replace_all(&result, "").to_string();
        result = quoted_text_re
            .replace_all(&result, |caps: &regex::Captures| {
                caps[0].trim_matches(|c| c == '\'' || c == '"').to_string()
            })
            .to_string();
    }

    // নামের জন্য জেনেরিক ক্লিনিং: শুধু প্রথম ২-৩ শব্দ নেওয়া এবং ক্যাপিটালাইজেশন
    if is_name {
        let words: Vec<&str> = result.split_whitespace().collect();
        result = words
            .into_iter()
            .take(3)
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                }
            })
            .collect::<Vec<String>>()
            .join(" ");
    }

    // শুরু এবং শেষের স্পেস ট্রিম
    result.trim().to_string()
}
