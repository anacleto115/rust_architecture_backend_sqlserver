use std::any::Any;
use chrono::{DateTime, Utc};

#[derive(Debug)]
pub struct ConvertionsHelper
{
    
}

impl ConvertionsHelper 
{
    pub fn concat_string(value: String, full_text: String) -> String 
    { 
        return (full_text + "\n " + &value).to_string();
    }
    
    pub fn vec_string_to_any(_data: Vec<String>) -> Vec<Box<dyn Any>>
    { 
        let mut _temp: Vec<Box<dyn Any>> = Vec::new();
        let iter = Clone::clone(&_data).into_iter();

        iter.for_each(|_x| { 
            _temp.push(Box::new(_x));
        });
        return _temp;
    }

    pub fn date_to_string(value: DateTime<Utc>) -> String 
    { 
        let mut response = value.to_string();
        if response.contains(" UTC")
        {
            response = response.replace(" UTC", "").to_string();
        }
        return response;
    }
}