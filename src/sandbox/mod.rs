use std::sync::Once;
use v8::{ContextScope, HandleScope, Local, Object};

pub static V8_INIT: Once = Once::new();



pub fn set_var(global: Local<Object>, scope: &mut ContextScope<HandleScope>, name: &str, value: &str) {
    let input = v8::String::new(scope, value).unwrap();
    let key = v8::String::new(scope, name).unwrap();

    global.set(scope, key.into(), input.into());
}

pub fn get_var(global: Local<Object>, scope: &mut ContextScope<HandleScope>, name: &str) -> String {
    let key = v8::String::new(scope, name).unwrap();

    let result = global.get(scope, key.into()).unwrap();

    result.to_rust_string_lossy(scope)
}
