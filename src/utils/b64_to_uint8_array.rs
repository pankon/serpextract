use base64::{
    Engine as _, alphabet,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
};
use std::error::Error;
use std::str::FromStr;
use std::sync::LazyLock;

static ENGINE: LazyLock<GeneralPurpose> = LazyLock::new(|| {
    GeneralPurpose::new(
        &alphabet::STANDARD,
        GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
    )
});

pub fn b64_to_uint8_array(input: &str) -> Result<String, Box<dyn Error>> {
    match ENGINE.decode(input) {
        Ok(data) => Ok(uint8_array_to_string_fast(&data)),
        Err(e) => Err(Box::new(e)),
    }
}

pub fn uint8_array_to_string_fast(vec: &Vec<u8>) -> String {
    vec.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
}

pub fn str_to_uint8_array_fast(data: &str) -> Vec<u8> {
    data.split(",").map(|a| u8::from_str(a).unwrap()).collect()
}

pub fn str_to_bigint(data: &str) -> num_bigint::BigInt {
    let data_array = str_to_uint8_array_fast(&data);
    let data_array = data_array.as_slice();
    num_bigint::BigInt::from_bytes_be(num_bigint::Sign::Plus, data_array)
}

pub fn hex_str_to_uint8_vec(hex_str: &String) -> Option<Vec<u8>> {
    if let Ok(val) = hex::decode(hex_str) {
        return Some(val);
    }

    None
}
