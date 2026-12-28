use dyn_clone::DynClone;

pub trait ProxyProvider: DynClone + Send + Sync {
    fn connection_string(&self) -> String;

    fn no_auth_connection_string(&self) -> String;

    fn user(&self) -> String;
    fn user_with_session(&self) -> String;
    fn password(&self) -> String;
}

dyn_clone::clone_trait_object!(ProxyProvider);

pub trait ProxyPool: DynClone + Send + Sync {
    fn get_proxy(&self) -> Box<dyn ProxyProvider>;
}

dyn_clone::clone_trait_object!(ProxyPool);