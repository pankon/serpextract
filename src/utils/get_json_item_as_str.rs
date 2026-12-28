use serde_json::{Map, Value};

pub fn get_json_obj_item_as_str(value: &Value, key: &str) -> String {
    let tmp = serde_json::to_string(value).unwrap();
    match value.as_object() {
        Some(obj) => {
            match obj.get(key) {
                Some(val) => val.to_string(),
                None => String::new()
            }
        }
        None => String::new()
    }
}
