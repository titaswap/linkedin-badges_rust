use reqwest::header::{HeaderMap, HeaderValue};

pub fn request_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();

    // আপনার দেওয়া হেডারগুলি যোগ করা হচ্ছে
    headers.insert(
        "Cookie",
        HeaderValue::from_static(
            r#"bcookie="v=2&57ssb5553a-de27-4aa3-8e26-3ba6e4872d6f"; ..."#
        ),
    );
    headers.insert(
        "Sec-Ch-Ua",
        HeaderValue::from_static(r#""Not;A=Brand";v="24", "Chromium";v="128""#),
    );
    headers.insert("Sec-Ch-Ua-Mobile", HeaderValue::from_static("?0"));
    headers.insert("Sec-Ch-Ua-Platform", HeaderValue::from_static(r#""Windows""#));
    headers.insert("Accept-Language", HeaderValue::from_static("en-US,en;q=0.9"));
    headers.insert("Upgrade-Insecure-Requests", HeaderValue::from_static("1"));

    headers.insert(
        "Accept",
        HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7"),
    );
    headers.insert("Sec-Fetch-Site", HeaderValue::from_static("none"));
    headers.insert("Sec-Fetch-Mode", HeaderValue::from_static("navigate"));
    headers.insert("Sec-Fetch-User", HeaderValue::from_static("?1"));
    headers.insert("Sec-Fetch-Dest", HeaderValue::from_static("document"));
    headers.insert("Accept-Encoding", HeaderValue::from_static("gzip, deflate, br"));
    headers.insert("Priority", HeaderValue::from_static("u=0, i"));
    headers.insert("Connection", HeaderValue::from_static("keep-alive"));

    headers
}
