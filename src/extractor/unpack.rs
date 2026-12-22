use crate::atoms::goto_info::GotoInfo;
use crate::extractor::b64_to_uint8_array::{b64_to_uint8_array, str_to_bigint, str_to_uint8_array_fast};
use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use log::error;
use num_bigint;
use sha2::digest::DynDigest;
use sha2::{Digest, Sha256};
use std::str::FromStr;
use std::sync::Once;
use v8::{Context, ContextScope, HandleScope, Local, Object};

static V8_INIT: Once = Once::new();

pub fn unpack(goto_info: &GotoInfo) -> String {
    V8_INIT.call_once(|| {
        let platform = v8::new_default_platform(0, false).make_shared();
        v8::V8::initialize_platform(platform);
        v8::V8::initialize();
    });

    let isolate = &mut v8::Isolate::new(Default::default());

    let scope = std::pin::pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);

    // String input from Rust.
    let first = b64_to_uint8_array(goto_info.data_chal[0][2][0].as_str().unwrap()).unwrap();
    let second = b64_to_uint8_array(goto_info.data_chal[0][2][1].as_str().unwrap()).unwrap();
    let stop_point = b64_to_uint8_array(goto_info.data_chal[0][2][2].as_str().unwrap()).unwrap();
    let iv = b64_to_uint8_array(goto_info.data_chal[1][1].as_str().unwrap()).unwrap();
    let data = b64_to_uint8_array(goto_info.data_chal[1][2].as_str().unwrap()).unwrap();

    let first_native_bigint = str_to_bigint(&first);
    let second_native_bigint = str_to_bigint(&second);
    let stop_point_bigint = str_to_bigint(&stop_point);

    let first_native_bigint_str = first_native_bigint.to_string();
    let second_native_bigint_str = second_native_bigint.to_string();
    let stop_point_bigint_str = stop_point_bigint.to_string();

    let processed = first_native_bigint.checked_add(&first_native_bigint).unwrap().modinv(&second_native_bigint);
    let processed_str = processed.unwrap().to_string();

    let global = context.global(scope);
    set_var(global, scope, "first", &first);
    set_var(global, scope, "second", &second);
    set_var(global, scope, "iv", &iv);
    set_var(global, scope, "data", &data);
    set_var(global, scope, "stopPoint", &stop_point);

    // results
    set_var(global, scope, "firstBig", "");
    set_var(global, scope, "secondBig", "");
    set_var(global, scope, "keyRaw", "");
    set_var(global, scope, "ivRaw", "");
    set_var(global, scope, "tmpKey", "");


    let source = v8::String::new(
        scope,
        r#"
                var kc;
                function mc() {
                    kc ||
                        (kc = {
                            T: BigInt(0),
                            oa: BigInt(1),
                            W: BigInt(8),
                            ea: BigInt(255),
                            ma: BigInt("0xffffffffffffffff"),
                        });
                    return kc;
                }
                var b = mc();
                function oc(a) {
                    a = a.split(",");
                    for (c = b.T, f = 0; f < a.length; f++) {
                        c = c <<
                                b.W |
                            BigInt(a[f]);
                    }
                    return c;
                }

                firstBig = oc(first);
                secondBig = oc(second);
                stopPoint = oc(stopPoint);
                let ivArray = iv.split(",");

                tmpKey = secondBig;
                do {
                    tmpKey = tmpKey * tmpKey % firstBig;
                } while ((tmpKey & b.ma) !== stopPoint);

                let h = tmpKey;
                let m = [];
                for (m = []; h > b.T;) { // T is 0
                    m.push(Number(h & b.ea)), h >>= b.W;
                }
                let k = new Uint8Array(m.length);
                for (h = 0; h < m.length; h++) {
                    k[h] = m[m.length - 1 - h];
                }

                keyRaw = "" + k;

                let w = new Uint8Array(12);
                w.set(ivArray, 12 - ivArray.length);

                ivRaw = "" + w;

                firstBig = firstBig.toString();
                secondBig = secondBig.toString();
                tmpKey = tmpKey.toString();
            "#,
    )
    .unwrap();

    let script = v8::Script::compile(scope, source, None).unwrap();
    script.run(scope);
    let key_raw = get_var(global, scope, "keyRaw");

    let iv_raw = get_var(global, scope, "ivRaw");

    let first_big = get_var(global, scope, "firstBig");

    let second_big = get_var(global, scope, "secondBig");
    let tmp_key = get_var(global, scope, "tmpKey");

    let mut hasher = Sha256::new();
    let unwrapped_u8: Vec<u8> = str_to_uint8_array_fast(&key_raw);
    Digest::update(&mut hasher, unwrapped_u8.as_slice());
    let processed_key = hasher.finalize();
    let processed_key = processed_key.as_slice();

    let iv_vec = str_to_uint8_array_fast(&iv_raw);

    let cipher = Aes256Gcm::new_from_slice(&processed_key).unwrap();
    let nonce = Nonce::from_slice(&iv_vec);

    let data = str_to_uint8_array_fast(&data);
    let decrypted = cipher.decrypt(nonce, data.as_ref());

    if let Err(e) = decrypted {
        error!("{}", e);
        return String::new();
    }

    let decrypted = decrypted.unwrap();
    String::from_utf8(decrypted).unwrap()
}

fn set_var(global: Local<Object>, scope: &mut ContextScope<HandleScope>, name: &str, value: &str) {
    let input = v8::String::new(scope, value).unwrap();
    let key = v8::String::new(scope, name).unwrap();

    global.set(scope, key.into(), input.into());
}

fn get_var(global: Local<Object>, scope: &mut ContextScope<HandleScope>, name: &str) -> String {
    let key = v8::String::new(scope, name).unwrap();

    let result = global.get(scope, key.into()).unwrap();

    result.to_rust_string_lossy(scope)
}
