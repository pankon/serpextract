use crate::extractor::extract_extra_goto_redirect::extract_extra_goto_redirect;
use crate::extractor::extract_returned_redirect::extract_returned_redirect;
use crate::proxy::api::ProxyProvider;
use crate::proxy::iploop::IpLoopProxy;
use actix_web::http::header::SET_COOKIE;
use log::{error, info};
use serde_json::Value;
use std::collections::HashMap;
use std::error::Error;
use std::str::FromStr;
use std::thread::sleep;
use std::time::Duration;
use wreq::header::{HeaderMap, HeaderName};
use wreq::{Client, Proxy, header};
use wreq_util::Emulation;
use wreq_util::emulate::Profile;

pub struct GotoResolver {
    proxy: IpLoopProxy,
}

impl GotoResolver {
    pub fn new(proxy: IpLoopProxy) -> Self {
        Self { proxy }
    }

    pub async fn get_my_ip(&self) -> Result<String, Box<dyn Error>> {
        let user = self.proxy.user_with_session();
        let client = Client::builder()
            .emulation(Emulation::Chrome149)
            .proxy(
                Proxy::http(self.proxy.no_auth_connection_string().clone())
                    .unwrap()
                    .basic_auth(&user, self.proxy.password().as_str()),
            )
            .proxy(
                Proxy::https(self.proxy.no_auth_connection_string().clone())
                    .unwrap()
                    .basic_auth(&user, self.proxy.password().as_str()),
            )
            .gzip(true)
            .brotli(true)
            .tls_cert_verification(false)
            .build()
            .unwrap();
        let resp = client.get("https://ipv4.wtfismyip.com/json").send().await?;

        let value: Value = resp.json().await?;
        info!("{:?}", value);

        Ok(String::new())
    }

    pub async fn resolve_goto(&self, goto: String) -> Result<(String, u32), Box<dyn Error>> {
        let mut client = self.flip_session();
        let mut url = "https://www.google.com".to_string() + goto.as_str();

        let mut headers = get_headers_android_157();
        let mut cookie_str = String::new();

        for i in 0..10 {
            if cookie_str != "" {
                headers.insert(
                    "Cookie",
                    header::HeaderValue::from_str(cookie_str.as_str()).unwrap(),
                );
            }
            info!("round: {i}: {goto}: {url}");
            let resp = client
                .get(url.clone())
                .headers(headers.clone())
                .send()
                .await?;

            let status = resp.status();
            let location = resp.headers().get("Location");
            if let Some(location) = location {
                info!("round: {i}: {goto}: resolved");
                return Ok((location.to_str()?.to_string(), i));
            }
            if let Some(encoding) = resp.headers().get("Content-Encoding")
                && let Ok(encoding) = encoding.to_str()
            {
                info!("encoding: {encoding}");
            } else {
                error!("no known encoding: {goto}");
            }

            let cookie = resp.headers().get_all("Set-Cookie");
            let mut new_cookie_str_vec = Vec::new();
            for item in cookie {
                info!("set-cookie: {}", item.to_str().unwrap().to_string());
                let cookie_def: Vec<String> = item
                    .to_str()
                    .unwrap()
                    .split(";")
                    .into_iter()
                    .map(|a| a.to_string())
                    .collect();
                if let Some(actual_cookie) = cookie_def.first().clone() {
                    new_cookie_str_vec.push(actual_cookie.clone());
                }
            }
            if !new_cookie_str_vec.is_empty() {
                new_cookie_str_vec.reverse();
                cookie_str = new_cookie_str_vec.join("; ");
            }

            let text = resp.text().await?;

            if status == 302 {
                if let Ok(ret) = extract_returned_redirect(text.clone())
                    && let Some(href) = ret
                {
                    return Ok((href, i));
                }
            }

            if status == 403 {
                client = self.flip_session();
                url = "https://www.google.com".to_string() + goto.as_str();
                info!("changing session and resetting goto");
                continue;
            }

            if let Ok(ret) = extract_extra_goto_redirect(text.clone()) {
                if let Some(href) = ret
                    && href != ""
                {
                    url = "https://www.google.com".to_string() + href.as_str();
                } else if i > 3 {
                    // we didn't get a challenge, switch clients
                    info!("round: {i}: {goto}: switching.");
                    // client = self.flip_session();
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }

            info!("round: {i} : {goto}: {:?}: {}", headers, text);
        }

        Ok((String::new(), 10000))
    }

    fn flip_session(&self) -> Client {
        let user = self.proxy.user_with_session();
        let client = Client::builder()
            .emulation(Emulation::Chrome149)
            .proxy(
                Proxy::http(self.proxy.no_auth_connection_string().clone())
                    .unwrap()
                    .basic_auth(&user, self.proxy.password().as_str()),
            )
            .proxy(
                Proxy::https(self.proxy.no_auth_connection_string().clone())
                    .unwrap()
                    .basic_auth(&user, self.proxy.password().as_str()),
            )
            .gzip(true)
            .brotli(true)
            .tls_cert_verification(false)
            .build()
            .unwrap();
        client
    }
}

fn get_headers_android_157() -> HeaderMap {
    let mut headers = header::HeaderMap::new();
    headers.insert("Rtt", header::HeaderValue::from_static("350"));
    headers.insert("Downlink", header::HeaderValue::from_static("1.55"));
    headers.insert(
        "Sec-Ch-Ua",
        header::HeaderValue::from_static(
            "\"Not-A.Brand\";v=\"99\", \"Google Chrome\";v=\"157\", \"Chromium\";v=\"157\"",
        ),
    );
    headers.insert("Sec-Ch-Ua-Mobile", header::HeaderValue::from_static("?1"));
    headers.insert(
        "Sec-Ch-Ua-Full-Version",
        header::HeaderValue::from_static("\"157.0.8103.38\""),
    );
    headers.insert("Sec-Ch-Ua-Arch", header::HeaderValue::from_static("\"\""));
    headers.insert(
        "Sec-Ch-Ua-Platform",
        header::HeaderValue::from_static("\"Android\""),
    );
    headers.insert(
        "Sec-Ch-Ua-Platform-Version",
        header::HeaderValue::from_static("\"15.0.0\""),
    );
    headers.insert(
        "Sec-Ch-Ua-Model",
        header::HeaderValue::from_static("\"Pixel 8\""),
    );
    headers.insert(
        "Sec-Ch-Ua-Bitness",
        header::HeaderValue::from_static("\"\""),
    );
    headers.insert("Sec-Ch-Ua-Wow64", header::HeaderValue::from_static("?0"));
    headers.insert("Sec-Ch-Ua-Full-Version-List", header::HeaderValue::from_static("\"Not-A.Brand\";v=\"99.0.0.0\", \"Google Chrome\";v=\"157.0.8103.38\", \"Chromium\";v=\"157.0.8103.38\""));
    headers.insert(
        "Sec-Ch-Ua-Form-Factors",
        header::HeaderValue::from_static("\"Mobile\""),
    );
    headers.insert(
        "Sec-Ch-Prefers-Color-Scheme",
        header::HeaderValue::from_static("light"),
    );
    headers.insert(
        "Upgrade-Insecure-Requests",
        header::HeaderValue::from_static("1"),
    );
    headers.insert("User-Agent", header::HeaderValue::from_static("Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Mobile Safari/537.36"));
    headers.insert("Accept", header::HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,image/jxl,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7"));
    headers.insert(
        "X-Browser-Channel",
        header::HeaderValue::from_static("stable"),
    );
    headers.insert("X-Browser-Year", header::HeaderValue::from_static("2026"));
    headers.insert(
        "X-Browser-Validation",
        header::HeaderValue::from_static("VYXrK9mXAThkJucu6/8aGMxX5cs="),
    );
    headers.insert(
        "X-Browser-Copyright",
        header::HeaderValue::from_static("Copyright 2026 Google LLC. All Rights Reserved."),
    );
    headers.insert(
        "X-Client-Data",
        header::HeaderValue::from_static("CKmdygEIlKHLAQiKoM0BCPuAlTAIz4WVMBiB/ZQw"),
    );
    headers.insert(
        "Sec-Fetch-Site",
        header::HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        "Sec-Fetch-Mode",
        header::HeaderValue::from_static("navigate"),
    );
    headers.insert("Sec-Fetch-User", header::HeaderValue::from_static("?1"));
    headers.insert(
        "Sec-Fetch-Dest",
        header::HeaderValue::from_static("document"),
    );
    headers.insert(
        "Referer",
        header::HeaderValue::from_static("https://www.google.com/"),
    );
    headers.insert(
        "Accept-Encoding",
        header::HeaderValue::from_static("gzip, deflate, br"),
    );
    headers.insert(
        "Accept-Language",
        header::HeaderValue::from_static("en-US,en;q=0.9"),
    );
    headers.insert("Priority", header::HeaderValue::from_static("u=0, i"));

    headers
}
