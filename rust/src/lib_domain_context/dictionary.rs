use std::collections::HashMap;
use std::any::Any;
use chrono::{DateTime, Utc};
use json::object;
use json::JsonValue;

pub struct Dictionary
{
    pub _content: HashMap<String, Box<dyn Any>>,
}

impl Dictionary
{
    pub fn new() -> Self 
    {
        return Self 
        { 
            _content: HashMap::new(),
        };
    }

    pub fn from_json(_value: JsonValue) -> Self 
    {
        let mut content: HashMap<String, Box<dyn Any>> = HashMap::new();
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
                content.insert(k.to_string(), Box::new(s));
            }
        }

        return Self 
        { 
            _content: content,
        };
    }

    pub fn contains_key(&mut self, _key: &str) -> bool
    {
        return self._content.contains_key(_key);
    }

    pub fn add(&mut self, _key: &str, _value: Box<dyn Any>) 
    {
        self._content.insert(_key.to_string(), _value);
    }

    pub fn remove(&mut self, _key: &str) 
    {
        self._content.remove(_key);
    }

    pub fn get<T: 'static>(&mut self, _key: &str) -> &T
    {
        //return self._content.get(&_key.to_string()).unwrap().downcast_ref::<T>().unwrap();
        return self._content.get(&_key.to_string()).and_then(|v| v.downcast_ref::<T>()).unwrap();
    }

    pub fn get_copy<T: 'static>(&mut self, _key: &str) -> T where T: Copy
    {
        return *self._content.get(&_key.to_string()).unwrap().downcast_ref::<T>().unwrap();
    }

    pub fn get_mut<T: 'static>(&mut self, _key: &str) -> &mut T
    {
        return self._content.get_mut(&_key.to_string()).unwrap().downcast_mut::<T>().unwrap();
    }

    pub fn get_option(&mut self, _key: &str) -> Option<&Box<dyn Any>>
    {
        return self._content.get(&_key.to_string());
    }

    pub fn is_empty(&mut self) -> bool
    {
        return self._content.is_empty();
    }

    pub fn to_json(&mut self) -> JsonValue
    {
        let mut _response = object!{};
        for (k, v) in &self._content
        {
            if let Some(s) = v.downcast_ref::<String>() 
            {
                _response[k] = JsonValue::String(s.clone());
            } 
            else if let Some(s) = v.downcast_ref::<&str>() 
            {
                _response[k] = JsonValue::String(s.to_string());
            }
            else if let Some(i) = v.downcast_ref::<i32>() 
            {
                _response[k] = JsonValue::Number((*i).into());
            } 
            else if let Some(f) = v.downcast_ref::<f64>() 
            {
                _response[k] = JsonValue::Number((*f).into());
            } 
            else if let Some(b) = v.downcast_ref::<bool>() 
            {
                _response[k] = JsonValue::Boolean(*b);
            } 
            else if let Some(d) = v.downcast_ref::<DateTime<Utc>>() 
            {
                _response[k] = JsonValue::String(d.to_string());
            } 
            else 
            {
                _response[k] = JsonValue::Null;
            }
        }
        return _response;
    }

    pub fn clone_obj(&mut self) -> Box<Dictionary>
    {
        let mut _temp: HashMap<String, Box<dyn Any>> = HashMap::new();
        for (key, value) in &self._content 
        {
            if let Some(i) = value.downcast_ref::<i32>() 
            {
                _temp.insert(key.clone(), Box::new(*i));
            } 
            if let Some(s) = value.downcast_ref::<String>() 
            {
                _temp.insert(key.clone(), Box::new(s.clone()));
            }
            if let Some(d) = value.downcast_ref::<DateTime<Utc>>() 
            {
                _temp.insert(key.clone(), Box::new(*d));
            } 
            if let Some(b) = value.downcast_ref::<bool>() 
            {
                _temp.insert(key.clone(), Box::new(*b));
            }
        }

        return Box::new(Dictionary 
        { 
            _content: _temp,
        });
    }
}