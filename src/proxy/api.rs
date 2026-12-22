pub trait ProxyProvider {
    fn connection_string(&self) -> String;
}