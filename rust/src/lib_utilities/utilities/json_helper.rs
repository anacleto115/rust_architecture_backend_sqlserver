use std::collections::HashMap;
use json::JsonValue;

pub struct JsonHelper
{
    
}

impl JsonHelper 
{
    pub fn convert_to_string(_data: HashMap<String, String>) -> String 
    { 
        return serde_json::to_string(&_data).unwrap();
    }
    
    pub fn convert_to_object(_data: String) -> HashMap<String, String>
    { 
        return serde_json::from_str(&_data).unwrap();
    }

    pub fn json_to_hashmap(_value: JsonValue) -> HashMap<String, String> 
    {
        let mut content: HashMap<String, String> = HashMap::new();
        if let JsonValue::Object(obj) = _value 
        {
            for (k, v) in obj.iter() 
            {
                let s = match v 
                {
                    JsonValue::String(s) => s.clone(),
                    JsonValue::Null => "null".to_string(),
                    _ => v.to_string(),
                };
                content.insert(k.to_string(), s);
            }
        }
        return content;
    }
}