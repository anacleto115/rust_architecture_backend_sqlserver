use crate::_dictionary::Dictionary;
use crate::_enumerables::Architecture;
use crate::_i_application::IApplication;
use crate::_i_configuration::IConfiguration;
use crate::_factory_application::FactoryApplication;
use crate::_factory_application_context::FactoryApplicationContext;
use crate::_i_token::IToken;
use crate::_token_service::TokenService;
use crate::_configuration::Configuration;
use crate::_json_helper::JsonHelper;
use std::collections::HashMap;
use chrono::{Utc};
use serde_json;

pub struct ServiceBase
{
    pub _i_application: Option<Box<dyn IApplication>>,
    _i_token: Option<Box<dyn IToken>>,
    _i_configuration: Option<Box<dyn IConfiguration>>,
}

impl ServiceBase
{
    pub fn new() -> Self 
    {
        return Self
        { 
            _i_application: None,
            _i_token: None,
            _i_configuration: None,
        };
    }

    pub fn load(&mut self, mut _data: &mut Dictionary)
    {
        let mut _response = Dictionary::new();
        if self._i_configuration.is_none()
        {
            self._i_configuration = Some(Box::new(Configuration::new()));
        }
        FactoryApplication::set(Some(Box::new(FactoryApplicationContext::new())));
        if self._i_token.is_none()
        {
            self._i_token = Some(Box::new(TokenService::new()));
        }

        let Some(ref mut _i_configuration) = self._i_configuration else { todo!() };
        _data.add("stringConnection", Box::new(_i_configuration.get("Default".to_string())));
        _data.add("Architecture", Box::new(Architecture::Services));
        if _data.contains_key("IApplication")
        {
            self._i_application = Some(_data.get_mut::<Box<dyn IApplication>>("IApplication").clone_obj());
        }
    }
    
    pub fn set_app(&mut self, _data: Option<Box<dyn IApplication>>)
    {
        self._i_application = _data;
    }
    
    pub fn get_app(&mut self) -> Option<Box<dyn IApplication>>
    {
        if self._i_application.is_none()
        {
            return None;
        }
        let Some(ref mut _i_application) = self._i_application else { todo!() };
        return Some(_i_application.clone_obj());
    }

    pub fn select(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response = Dictionary::new();

        let Some(ref mut _i_application) = self._i_application else { todo!() };
        let Some(ref mut _i_token) = self._i_token else { todo!() };
        if !_i_token.validate(&mut _data) 
        {
            _response.add("Error", Box::new("lbNoAuthenticate"));
            return _response;
        }

        _response = _i_application.select(_data);
        if _response.contains_key("Error") 
        {
            return _response;
        }
        let mut _string_entities = "".to_string();
        for (_k, _v) in &(_response.get::<Dictionary>("Entities"))._content
        {
            if let Some(s) = _v.downcast_ref::<HashMap<String, String>>() 
            {
                if _string_entities != ""
                {
                    _string_entities = _string_entities + ",";
                }
                _string_entities = _string_entities +
                    "\"" + _k + "\"" + ":" +
                    &serde_json::to_string(s).unwrap();
            } 
        }

        _response.add("Entities", Box::new("{".to_owned() + &_string_entities + "}"));
        _response.add("Date", Box::new(Utc::now()));
        return _response;
    }

    pub fn insert(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response = Dictionary::new();
        
        if !_data.contains_key("Entity") 
        {
            _response.add("Error", Box::new("lbMissingInfo"));
            return _response;
        }
        let mut _entity = JsonHelper::json_to_hashmap(json::parse(
            _data.get::<String>("Entity")).unwrap());

        let Some(ref mut _i_application) = self._i_application else { todo!() };
        let Some(ref mut _i_token) = self._i_token else { todo!() };
        if !_i_token.validate(&mut _data) 
        {
            _response.add("Error", Box::new("lbNoAuthenticate"));
            return _response;
        }

        _data.add("Entity", Box::new(_entity));
        _response = _i_application.insert(_data);
        if _response.contains_key("Error") 
        {
            return _response;
        }

        let mut _resp = serde_json::to_string(
            _response.get::<HashMap<String, String>>("Entity")).unwrap();
        _response.add("Entity", Box::new(_resp));
        _response.add("Date", Box::new(Utc::now()));
        return _response;
    }

    pub fn update(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response = Dictionary::new();
        
        if !_data.contains_key("Entity") 
        {
            _response.add("Error", Box::new("lbMissingInfo"));
            return _response;
        }
        let mut _entity = JsonHelper::json_to_hashmap(json::parse(
            _data.get::<String>("Entity")).unwrap());

        let Some(ref mut _i_application) = self._i_application else { todo!() };
        let Some(ref mut _i_token) = self._i_token else { todo!() };
        if !_i_token.validate(&mut _data) 
        {
            _response.add("Error", Box::new("lbNoAuthenticate"));
            return _response;
        }

        _data.add("Entity", Box::new(_entity));
        _response = _i_application.update(_data);
        if _response.contains_key("Error") 
        {
            return _response;
        }

        let mut _resp = serde_json::to_string(
            _response.get::<HashMap<String, String>>("Entity")).unwrap();
        _response.add("Entity", Box::new(_resp));
        _response.add("Date", Box::new(Utc::now()));
        return _response;
    }

    pub fn delete(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response = Dictionary::new();
        
        if !_data.contains_key("Entity") 
        {
            _response.add("Error", Box::new("lbMissingInfo"));
            return _response;
        }
        let mut _entity = JsonHelper::json_to_hashmap(json::parse(
            _data.get::<String>("Entity")).unwrap());

        let Some(ref mut _i_application) = self._i_application else { todo!() };
        let Some(ref mut _i_token) = self._i_token else { todo!() };
        if !_i_token.validate(&mut _data) 
        {
            _response.add("Error", Box::new("lbNoAuthenticate"));
            return _response;
        }

        _data.add("Entity", Box::new(_entity));
        _response = _i_application.delete(_data);
        if _response.contains_key("Error") 
        {
            return _response;
        }

        let mut _resp = serde_json::to_string(
            _response.get::<HashMap<String, String>>("Entity")).unwrap();
        _response.add("Entity", Box::new(_resp));
        _response.add("Date", Box::new(Utc::now()));
        return _response;
    }

    pub fn clone_obj(&mut self) -> Box<ServiceBase>
    {
        let _has_application = !self._i_application.is_none();
        let _has_token = !self._i_token.is_none();
        let _has_i_configuration = !self._i_configuration.is_none();
        let mut service = Box::new(ServiceBase::new());

        if _has_application
        {
            let Some(ref mut _i_application) = self._i_application else { todo!() };
            service._i_application = Some(_i_application.clone_obj());
        }
        if _has_token
        {
            let Some(ref mut _i_token) = self._i_token else { todo!() };
            service._i_token = Some(_i_token.clone_obj());
        }
        if _has_i_configuration
        {
            let Some(ref mut _i_configuration) = self._i_configuration else { todo!() };
            service._i_configuration = Some(_i_configuration.clone_obj());
        }
        return service;
    }
}