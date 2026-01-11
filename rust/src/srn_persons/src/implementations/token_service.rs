use crate::_dictionary::Dictionary;
use crate::_service_data::ServiceData;
use crate::_i_token::IToken;
use chrono::{Utc};

pub struct TokenService
{

}

impl TokenService
{
    pub fn new() -> Self 
    {
        return Self { };
    }
}

impl IToken for TokenService
{
    fn validate(&mut self, mut _data: &mut Dictionary) -> bool
    {
        if !_data.contains_key("Bearer") 
        {
            return false;
        }
        let bearer = _data.get::<String>("Bearer").to_string();
        if bearer != ServiceData::key_token()
        {
            return false;
        }
        return true;
    }

    fn authenticate(&mut self, mut _data: Dictionary) -> String
    {
        if !_data.contains_key("User") ||
           _data.get::<String>("User").to_string() != ServiceData::user_data()
        {
            _data.add("Error", Box::new("lbMissingInfo".to_string()));
            return _data.to_json().dump();
        }
        _data.add("Token", Box::new(ServiceData::key_token()));
        _data.add("Expires", Box::new(Utc::now().to_string()));
        return _data.to_json().dump();
    }

    fn clone_obj(&mut self) -> Box<dyn IToken>
    {
        return Box::new(TokenService { });
    }
}