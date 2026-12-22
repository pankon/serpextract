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
use crate::extractor::unpack::V8_INIT;
use crate::sandbox::set_var;

pub fn unpack_from_challenge(challenge_str: String) -> String {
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

    let global = context.global(scope);
    set_var(global, scope, "challengeStr", &challenge_str);

    let source = v8::String::new(
        scope,
        r#"
               function ja(a) {
                    if (!a || typeof BigInt !== "function") return null;
                    a = a.split(".");
                    if (a.length !== 4) return null;
                    var b = /^[0-9a-f]+$/;
                    if (
                        !(b.test(a[0]) && b.test(a[1]) &&
                            /^[0-9a-f]{1,16}$/.test(a[2]) &&
                            /^[0-9a-f]{64}$/.test(a[3]))
                    ) return null;
                    b = BigInt("0x" + a[0]);
                    var d = BigInt("0x" + a[1]), g = BigInt(1);
                    if (b <= g || d <= g || d >= b) return null;
                    g = BigInt("0x" + a[2]);
                    for (var f = new Uint8Array(32), n = 0; n < 32; n++) {
                        f[n] = Number("0x" + a[3].slice(n * 2, n * 2 + 2));
                    }
                    return { ba: b, seed: d, aa: g, ca: f };
                }

                a(challengeStr);
            "#,
    )
        .unwrap();

    let script = v8::Script::compile(scope, source, None).unwrap();
    let result = script.run(scope).unwrap();
    let result = result.to_rust_string_lossy(scope);

    String::new()
}

