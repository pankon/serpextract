use crate::proxy::api::ProxyProvider;
use short_uuid::short;

#[derive(Clone)]
pub struct IpLoopProxy {
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
    pub session_id: Option<String>,
    pub user_id: String,
    pub password: String,
}

impl ProxyProvider for IpLoopProxy {
    fn connection_string(&self) -> String {
        let user = self.user();

        format!("http://{user}:{}@v2-proxy.iploop.io:7000", self.password)
    }

    fn no_auth_connection_string(&self) -> String {
        "http://v2-proxy.iploop.io:7000".to_string()
    }

    fn user(&self) -> String {
        let mut user = self.user_id.clone();

        if let Some(country) = &self.country {
            user += format!("-country-{}", country).as_str();
        }

        if let Some(state) = &self.state {
            user += format!("-state-{}", state).as_str();
        }

        if let Some(city) = &self.city {
            user += format!("-city-{}", city).as_str();
        }

        if let Some(session_id) = &self.session_id {
            user += format!("-session-{}", session_id).as_str();
        }
        user
    }

    fn user_with_session(&self) -> String {
        let mut user = self.user_id.clone();

        if let Some(country) = &self.country {
            user += format!("-country-{}", country).as_str();
        }

        if let Some(state) = &self.state {
            user += format!("-state-{}", state).as_str();
        }

        if let Some(city) = &self.city {
            user += format!("-city-{}", city).as_str();
        }

        let shortened_uuid = short!();
        user += format!("-session-{}", shortened_uuid).as_str();
        user
    }

    fn password(&self) -> String {
        self.password.to_string()
    }
}
