use crate::proxy::api::ProxyProvider;

#[derive(Clone)]
pub struct BasicAuthProxy {
    pub addr: String,
    pub port: String,
    pub user: String,
    pub password: String,
}

impl ProxyProvider for BasicAuthProxy {
    fn connection_string(&self) -> String {
        format!(
            "http://{}:{}@{}:{}",
            self.user, self.password, self.addr, self.port
        )
    }

    fn no_auth_connection_string(&self) -> String {
        format!("http://{}:{}", self.addr, self.port)
    }

    fn user(&self) -> String {
        self.user.clone()
    }

    fn user_with_session(&self) -> String {
        self.user.clone()
    }

    fn password(&self) -> String {
        self.password.clone()
    }
}
