pub trait ProxyProvider {
    fn connection_string(&self) -> String;

    fn no_auth_connection_string(&self) -> String;

    fn user(&self) -> String;
    fn user_with_session(&self) -> String;
    fn password(&self) -> String;
}