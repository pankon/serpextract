use crate::engine::fingerprint::Fingerprint;
use crate::proxy::api::ProxyProvider;
use std::error::Error;
use wreq::header::{HeaderMap, HeaderValue};
use wreq::{Client, EmulationBuilder, Proxy};
use wreq_util::{Emulation, Profile};

pub struct ClientBuilder {}

impl ClientBuilder {
    pub fn build_client(
        proxy_provider: &Box<dyn ProxyProvider>,
    ) -> Result<(Client, Fingerprint), Box<dyn Error>> {
        // we need to set the user agent here???

        let user = proxy_provider.user_with_session();
        let password = proxy_provider.password();
        let mut http_proxy =
            Proxy::http(proxy_provider.no_auth_connection_string().clone()).unwrap();

        let mut https_proxy =
            Proxy::https(proxy_provider.no_auth_connection_string().clone()).unwrap();

        if user.is_empty() && password.is_empty() {
            http_proxy = http_proxy.basic_auth(&user, &password);
            https_proxy = https_proxy.basic_auth(&user, &password);
        }

        let user_agent = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36";
        let mut headers = HeaderMap::new();
        headers.insert("User-Agent", HeaderValue::from_static(user_agent));

        let emulation = Emulation::builder().profile(Profile::Chrome149).build();

        let client = Client::builder()
            .emulation(emulation)
            .default_headers(headers) // close enough for now
            .proxy(http_proxy)
            .proxy(https_proxy)
            .gzip(true)
            .brotli(true)
            .tls_cert_verification(false)
            .build()
            .unwrap();

        let mut fingerprint = Fingerprint {
            window: Default::default(),
        };

        fingerprint.window.navigator.user_agent = user_agent.to_string();
        fingerprint.window.navigator.language = "en-US".to_string();
        fingerprint.window.navigator.hardware_concurrency = 4;
        fingerprint.window.screen.width = 1440;
        fingerprint.window.screen.height = 900;
        fingerprint.window.screen.height = 900;
        fingerprint.window.device_pixel_ratio = 1.0; // not sure about this

        Ok((client, fingerprint))
    }
}
