use crate::atoms::goto_info::GotoInfo;
use crate::extractor::unpack::V8_INIT;
use crate::sandbox::{exec_in_scope_no_ret, get_var, set_var};
use crate::utils::b64_to_uint8_array::{
    b64_to_uint8_array, hex_str_to_uint8_vec, str_to_uint8_array_fast, uint8_array_to_string_fast,
};
use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use log::{error, info};
use num_bigint;
use num_bigint::BigInt;
use sha2::digest::DynDigest;
use sha2::{Digest, Sha256};
use std::ops::{BitAnd, Mul};
use std::str::FromStr;
use std::sync::Once;
use std::time::Instant;
use url::Url;
use v8::{Context, ContextScope, HandleScope, Local, Object};

pub fn unpack_from_challenge(challenge_str: String, redirect_link: String) -> String {
    V8_INIT.call_once(|| {
        let platform = v8::new_default_platform(0, false).make_shared();
        v8::V8::initialize_platform(platform);
        v8::V8::initialize();
    });

    info!("finding interstitial for {challenge_str}");

    let isolate = &mut v8::Isolate::new(Default::default());

    let scope = std::pin::pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);

    // String input from Rust.

    let global = context.global(scope);
    set_var(global, scope, "input", &challenge_str);
    set_var(global, scope, "tmpKey", "");
    set_var(global, scope, "setup", "");
    set_var(global, scope, "seed", "");
    set_var(global, scope, "b", "");
    set_var(global, scope, "specialArray", "");
    set_var(global, scope, "targetHashArray", "");
    set_var(global, scope, "areArraysEqual", "");
    // start time
    exec_in_scope_no_ret(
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
        b = mc();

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

        function hexToUint32(hexInput) {
            for (var f = new Uint8Array(32), n = 0; n < 32; n++) {
                f[n] = Number("0x" + hexInput.slice(n * 2, n * 2 + 2));
            }
            return f;
        }

        function bigIntSpecialToUint32Array(seedBigInt) {
            var r = seedBigInt.toString(16),
                                    u = Math.ceil(r.length / 2);
                                r = r.padStart(
                                    u *
                                        2,
                                    "0",
                                );
                                for (
                                    var D = new Uint8Array(u), y = 0; y < u; y++
                                ) {
                                    D[y] = Number(
                                        "0x" + r.slice(y * 2, y * 2 + 2),
                                    );
                                }

            return D;
        }

        function ma(a, b) {
            return a.length === b.length && a.every(function (d, g) {
                return d === b[g];
            });
        }

    setup = ja(input);
    targetHashArray = setup.ca;
    function spinIt(s) {
        let tmp = s;
        do {
            tmp = tmp * tmp % setup.ba;
        } while (
            (tmp & b.ma) !== setup.aa
        );
        return tmp;
    }
 "#,
    );

    let source = v8::String::new(
        scope,
        r#"
        seed = setup.seed;
        setup.seed = spinIt(seed);
        specialArray = bigIntSpecialToUint32Array(setup.seed);
        tmpKey = setup.seed.toString(16);
 "#,
    )
    .unwrap();
    let loop_script = std::pin::pin!(v8::Script::compile(scope, source, None).unwrap());

    let source = v8::String::new(
        scope,
        r#"
        areArraysEqual = ma(specialArray, targetHashArray);
 "#,
    )
    .unwrap();
    let break_script = std::pin::pin!(v8::Script::compile(scope, source, None).unwrap());

    let start = Instant::now();
    let mut was_success = false;
    for i in 0..100 {
        loop_script.run(scope);

        let input = get_var(global, scope, "input");
        let seed = get_var(global, scope, "seed");
        let special_array = get_var(global, scope, "specialArray");
        let target_hash_array = get_var(global, scope, "targetHashArray");
        let tmp_key = get_var(global, scope, "tmpKey");

        let mut hasher = Sha256::new();
        let unwrapped_u8: Vec<u8> = str_to_uint8_array_fast(&special_array);
        Digest::update(&mut hasher, unwrapped_u8.as_slice());
        let processed_key = hasher.finalize();
        let processed_key = processed_key.as_slice();
        let special_array_new = uint8_array_to_string_fast(&processed_key.to_vec());
        set_var(global, scope, "specialArray", special_array_new.as_str());

        break_script.run(scope);

        if special_array_new == target_hash_array {
            was_success = true;
            break;
        }
    }

    if !was_success {
        return String::new();
    }

    let elapsed_ms = start.elapsed().as_millis() + 9;
    let tmp_key = get_var(global, scope, "tmpKey");
    // let key_raw = get_var(global, scope, "keyRaw");
    //
    // let segs: Vec<String> = challenge_str
    //     .split(".")
    //     .into_iter()
    //     .map(|a| a.to_string())
    //     .collect();
    //
    // let ba = BigInt::parse_bytes(segs[0].as_bytes(), 16).unwrap();
    // let mut seed = BigInt::parse_bytes(segs[1].as_bytes(), 16).unwrap();
    // let lower_target = BigInt::parse_bytes(segs[2].as_bytes(), 16).unwrap();
    // // target sha is segs[3]
    // let sha_target = hex_str_to_uint8_vec(&segs[3]);
    //
    // let mask = BigInt::parse_bytes("ffffffffffffffff".as_bytes(), 16).unwrap();

    // while seed.clone().bitand(&mask) != lower_target {
    //     let current = seed.clone().bitand(&mask).to_string();
    //     let lower_target_str = lower_target.to_string();
    //     let clone = seed.clone();
    //     let mult = clone.modinv(&ba).unwrap();
    //     let mod_out = clone.mul(&seed);
    //     seed = mod_out;
    // }
    redirect_link + format!("&pows={}&powl={}", tmp_key, elapsed_ms).as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_challenge() {
        let challenge_str = "60b42c1f24a93268baf3747109e55d1cc763b501a72aaedd63856d051e2aa5922a25683dd2c94a766df77d7e4f6ea5e197eae3c77fa1d456d067d854aea6711789d352abba2910cfd52f01c9d12f4943775cb3d1c378c065fa450a232a84bd3ca4fae533a68043b45f7ed24344c0f4aacfd6cebd408903e78e1948fb3b485f3b.1934fc35188fdb8620b6c57beaf81ad4869058caa801139807b3e6c4e6f3f6b56e6b88532b407fe03d0a09cc3410b5c8b58668116d00b6ec6aa517c48487b5352a7d16d2c5d8dcd474f5d90dce49a8950dc92275415d81e007a09c865ff9af59bcd7dbef6813056dc94e92034a1a5eab6b785b55d09661a3928585874f504bd1.86517ae0866a1e04.72a7c0a2cbbbd23f42910735090e3240007c1a13c4ed8fcdda25e37017088528";
        let result = unpack_from_challenge(challenge_str.to_string(), "/goto?url=bcd".to_string());
        assert_eq!("https://www.google.com/goto?url=bcd&pow=a&powl=3", result);
    }
}
