use crate::extractor::extract_extra_goto_redirect::{
    extract_extra_goto_redirect, extract_extra_goto_redirect_from_challenge,
};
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
use wreq::{
    Client, Emulation,
    header::{self, HeaderMap, HeaderValue, OrigHeaderMap},
    http2::{Http2Options, PseudoId, PseudoOrder},
    tls::{AlpnProtocol, TlsOptions, TlsVersion},
};
use wreq::{Method, Proxy, Request, RequestBuilder, Uri};
use wreq_util::emulate::Profile;

pub struct GotoResolver {
    proxy: IpLoopProxy,
    cookies: HashMap<String, String>,
}

impl GotoResolver {
    pub fn new(proxy: IpLoopProxy, cookies: HashMap<String, String>) -> Self {
        Self { proxy, cookies }
    }

    pub async fn get_my_ip(&self) -> Result<String, Box<dyn Error>> {
        let client = self.flip_session();
        let resp = client.get("https://ipv4.wtfismyip.com/json").send().await?;

        let value: Value = resp.json().await?;
        info!("{:?}", value);

        Ok(String::new())
    }

    pub async fn resolve_goto(&self, goto: String) -> Result<(String, u32), Box<dyn Error>> {
        let mut client = self.flip_session();
        let mut url = "https://www.google.com".to_string() + goto.as_str();

        let mut headers = get_headers_android_157();
        let mut cookies = self.cookies.clone();

        for i in 0..10 {
            tokio::time::sleep(Duration::from_secs(3)).await;
            for key in vec!["SEARCH_SAMESITE", "NID", "__Secure-STRP", "AEC"] {
                if let Some(value) = cookies.get(key) {
                    headers.insert(
                        "Cookie",
                        header::HeaderValue::from_str(format!("{key}={value}").as_str()).unwrap(),
                    );
                }
            }

            info!("round: {i}: {goto}: {url}");
            let req = client
                .request(Method::GET, Uri::from_str(&url).unwrap())
                .headers(headers.clone())
                .build()?;

            let resp = client.execute(req).await?;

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
            // let mut new_cookie_str_vec = Vec::new();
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
                    let cookie_key_value: Vec<String> = actual_cookie
                        .split("=")
                        .into_iter()
                        .map(|a| a.to_string())
                        .collect();
                    cookies.insert(cookie_key_value[0].clone(), cookie_key_value[1].clone());
                }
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
                cookies = self.cookies.clone();
                client = self.flip_session();
                url = "https://www.google.com".to_string() + goto.as_str();
                info!("changing session and resetting goto");
                continue;
            }

            if let Ok(ret) = extract_extra_goto_redirect_from_challenge(text.clone()) {
                if let Some(path_and_query) = ret
                    && path_and_query != ""
                {
                    url = "https://www.google.com".to_string() + path_and_query.as_str();
                } else if i > 1 {
                    if let Ok(ret) = extract_extra_goto_redirect(text.clone()) {
                        if let Some(href) = ret
                            && href != ""
                        {
                            cookies = self.cookies.clone();
                            client = self.flip_session();
                        }
                    }
                }

                info!("round: {i}: {goto}: switched? {url}");
            } else {
                client = self.flip_session();
            }

            info!("round: {i} : {goto}: {:?}: {}", headers, text);
        }

        Ok((String::new(), 10000))
    }

    fn flip_session(&self) -> Client {
        let user = self.proxy.user_with_session();

        let client = Client::builder()
            .emulation(build_emulation())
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

// https://github.com/0x676e67/wreq/blob/main/examples/emulate.rs
macro_rules! join {
    ($sep:expr, $first:expr $(, $rest:expr)*) => {
        concat!($first $(, $sep, $rest)*)
    };
}

fn build_emulation() -> Emulation {
    let tls = TlsOptions::builder()
        .enable_ocsp_stapling(true)
        .curves_list(join!(":", "X25519", "P-256", "P-384"))
        .cipher_list(join!(
            ":",
            "TLS_AES_128_GCM_SHA256",
            "TLS_AES_256_GCM_SHA384",
            "TLS_CHACHA20_POLY1305_SHA256",
            "TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256",
            "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256",
            "TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384",
            "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384",
            "TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256",
            "TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256",
            "TLS_ECDHE_RSA_WITH_AES_128_CBC_SHA",
            "TLS_ECDHE_RSA_WITH_AES_256_CBC_SHA",
            "TLS_RSA_WITH_AES_128_GCM_SHA256",
            "TLS_RSA_WITH_AES_256_GCM_SHA384",
            "TLS_RSA_WITH_AES_128_CBC_SHA",
            "TLS_RSA_WITH_AES_256_CBC_SHA"
        ))
        // .tls13_cipher_list(vec![
        //     Tls13Cipher::AES_128_GCM_SHA256,
        //     Tls13Cipher::AES_256_GCM_SHA384,
        //     Tls13Cipher::CHACHA20_POLY1305_SHA256,
        // ])
        .sigalgs_list(join!(
            ":",
            // "0xdada",
            // "0x904",
            // "0x905",
            // "0x906",
            "ecdsa_secp256r1_sha256",
            "rsa_pss_rsae_sha256",
            "rsa_pkcs1_sha256",
            "ecdsa_secp384r1_sha384",
            "rsa_pss_rsae_sha384",
            "rsa_pkcs1_sha384",
            "rsa_pss_rsae_sha512",
            "rsa_pkcs1_sha512"
        ))
        .enable_ech_grease(true)
        .grease_enabled(true)
        .alpn_protocols([AlpnProtocol::HTTP2, AlpnProtocol::HTTP1])
        .min_tls_version(TlsVersion::TLS_1_2)
        .max_tls_version(TlsVersion::TLS_1_3)
        .build();

    // HTTP/2 options config
    let http2 = Http2Options::builder()
        .initial_stream_id(3)
        .initial_window_size(16777216)
        .initial_connection_window_size(16711681 + 65535)
        .headers_pseudo_order(
            PseudoOrder::builder()
                .extend([
                    PseudoId::Method,
                    PseudoId::Path,
                    PseudoId::Authority,
                    PseudoId::Scheme,
                ])
                .build(),
        )
        .build();

    let emulation = Emulation::builder()
        .tls_options(tls)
        .http2_options(http2)
        .headers(get_headers_android_157())
        .build(Default::default());
    emulation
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
