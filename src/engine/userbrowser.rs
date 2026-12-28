use crate::engine::client_builder::ClientBuilder;
use crate::engine::fingerprint::Fingerprint;
use crate::proxy::api::ProxyProvider;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::str::FromStr;
use std::time::SystemTime;
use wreq::{
    Client, Emulation, Method, RequestBuilder, Response, Uri,
    header::{self, HeaderMap, HeaderValue, OrigHeaderMap},
    http2::{Http2Options, PseudoId, PseudoOrder},
    tls::{AlpnProtocol, TlsOptions, TlsVersion},
};
use wreq::{Proxy, Request};

#[derive(Clone)]
pub struct UserBrowser<T>
where
    T: Default + Clone, // for real cache we would need serialize/deserialize of state, client, proxy, etc.
{
    pub uuid: String,
    pub client: Client,
    pub fingerprint: Fingerprint,
    pub state: T,
    pub proxy: Box<dyn ProxyProvider>,
    pub special_headers: HeaderMap,
    pub simple_cookies: HashMap<String, String>,
    pub simple_local_storage: HashMap<String, String>,
    pub expiry: Option<SystemTime>,
    pub usage_count: usize,
    pub is_invalid: bool,
}

impl<T> UserBrowser<T>
where
    T: Default + Clone,
{
    pub fn new(proxy: Box<dyn ProxyProvider>, uuid: String) -> Self {
        // we can change this later probably
        let (client, fingerprint) = ClientBuilder::build_client(&proxy).unwrap();

        Self {
            uuid,
            client,
            fingerprint,
            state: T::default(),
            proxy,
            special_headers: Default::default(),
            simple_cookies: Default::default(),
            simple_local_storage: Default::default(),
            expiry: None,
            usage_count: 0,
            is_invalid: false,
        }
    }

    pub fn request(&self, method: Method, url: String) -> Option<RequestBuilder> {
        let client = self.client.clone();
        let request_builder = client
            .request(method, Uri::from_str(&url).unwrap())
            .headers(self.special_headers.clone());

        Some(request_builder)
    }

    pub async fn execute(&mut self, request: Request) -> Result<Response, Box<dyn Error>> {
        let client = self.client.clone();
        match client.execute(request).await {
            Ok(resp) => {
                let cookie = resp.headers().get_all("Set-Cookie");
                for item in cookie {
                    let cookie_def: Vec<String> = item
                        .to_str()?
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
                        self.simple_cookies
                            .insert(cookie_key_value[0].clone(), cookie_key_value[1].clone());
                    }
                }
                Ok(resp)
            }
            Err(e) => Err(Box::new(e)),
        }
    }

    pub async fn get(&mut self, url: String) -> Result<Response, Box<dyn Error>> {
        match self.request(Method::GET, url.clone()) {
            Some(req) => self.execute(req.build()?).await,
            None => Err(format!("could not construct request: {}", url).into()),
        }
    }

    pub fn update_state(&mut self, state: T) -> T {
        self.state = state;
        self.state.clone()
    }
}
