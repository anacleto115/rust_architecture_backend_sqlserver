use crate::_i_parser::IParser;
use crate::_dictionary::Dictionary;
use crate::_enumerables::Architecture;
use crate::_i_repository::IRepository;
use crate::_factory_repository::FactoryRepository;
use crate::_factory_repository_context::FactoryRepositoryContext;
use std::collections::HashMap;

pub struct App<T>
{
    pub _parser: Option<Box<dyn IParser<T>>>,
    pub _i_repository: Option<Box<dyn IRepository>>,
}

impl<T: Clone + 'static> App<T>
{
    pub fn new() -> Self 
    {
        return Self
        { 
            _parser: None,
            _i_repository: None,
        };
    }    

    pub fn load(&mut self, mut _data: &mut Dictionary)
    {
        let mut _response = Dictionary::new();
        FactoryRepository::set(Some(Box::new(FactoryRepositoryContext::new())));
        if _data.contains_key("IRepository")
        {
            self._i_repository = Some(_data.get_mut::<Box<dyn IRepository>>("IRepository").clone_obj());
        }
    }

    pub fn has_parser(&mut self, mut _data: &mut Dictionary) -> bool
    {
        let mut response = false;
        if !_data.contains_key("Architecture")
        {
            return response;
        }
        let _architecture: Architecture = _data.get::<Architecture>("Architecture").clone();
        if _architecture == Architecture::Services
        {
            response = true;
        }
        return response;
    }

    pub fn select(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response = Dictionary::new();

        let _has_parser = self.has_parser(&mut _data);
        let Some(ref mut _i_repository) = self._i_repository else { todo!() };
        let Some(ref mut _parser) = self._parser else { todo!() };

        _response = _i_repository.select(_data);
        if _response.contains_key("Entities") && _has_parser
        {
            let mut _count: i32 = 0;
            let mut _dic = Dictionary::new();

            let _l: Vec<T> = _response.get::<Vec<T>>("Entities").clone();            
            for mut _item in _l
            {
                _dic.add(&_count.to_string(), Box::new(_parser.to_dictionary(Some(Box::new(_item.clone())))));
                _count = _count + 1;
            }
            _response.add("Entities", Box::new(_dic));
        }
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

        let _has_parser = self.has_parser(&mut _data);
        let Some(ref mut _i_repository) = self._i_repository else { todo!() };
        let Some(ref mut _parser) = self._parser else { todo!() };

        let mut _entity: Option<Box<T>> = None;
        if _has_parser
        {
            let _ent = _parser.to_entity(
                _data.get::<HashMap<String, String>>("Entity").clone());
            _data.add("Entity", _ent);
        }
        _entity = Some(Box::new(_data.get::<T>("Entity").clone()));
        if _has_parser && !_parser.validate(_entity)
        {
            _response.add("Error", Box::new("lbMissingInfo"));
            return _response;
        }
        _response = _i_repository.insert(_data);
        if _has_parser && _response.contains_key("Entity")
        {
            _entity = Some(Box::new(_response.get::<T>("Entity").clone()));
            _response.add("Entity", Box::new(_parser.to_dictionary(_entity)));
        }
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

        let _has_parser = self.has_parser(&mut _data);
        let Some(ref mut _i_repository) = self._i_repository else { todo!() };
        let Some(ref mut _parser) = self._parser else { todo!() };

        let mut _entity: Option<Box<T>> = None;
        if _has_parser
        {
            let _ent = _parser.to_entity(
                _data.get::<HashMap<String, String>>("Entity").clone());
            _data.add("Entity", _ent);
        }
        _entity = Some(Box::new(_data.get::<T>("Entity").clone()));
        if _has_parser && !_parser.validate(_entity)
        {
            _response.add("Error", Box::new("lbMissingInfo"));
            return _response;
        }
        _response = _i_repository.update(_data);
        if _has_parser && _response.contains_key("Entity")
        {
            _entity = Some(Box::new(_response.get::<T>("Entity").clone()));
            _response.add("Entity", Box::new(_parser.to_dictionary(_entity)));
        }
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

        let _has_parser = self.has_parser(&mut _data);
        let Some(ref mut _i_repository) = self._i_repository else { todo!() };
        let Some(ref mut _parser) = self._parser else { todo!() };

        let mut _entity: Option<Box<T>> = None;
        if _has_parser
        {
            let _ent = _parser.to_entity(
                _data.get::<HashMap<String, String>>("Entity").clone());
            _data.add("Entity", _ent);
        }
        _entity = Some(Box::new(_data.get::<T>("Entity").clone()));
        if _has_parser && !_parser.validate(_entity)
        {
            _response.add("Error", Box::new("lbMissingInfo"));
            return _response;
        }
        _response = _i_repository.delete(_data);
        if _has_parser && _response.contains_key("Entity")
        {
            _entity = Some(Box::new(_response.get::<T>("Entity").clone()));
            _response.add("Entity", Box::new(_parser.to_dictionary(_entity)));
        }
        return _response;
    }
    
    pub fn clone_obj(&mut self) -> Box<App<T>>
    {
        let _has_repository = !self._i_repository.is_none();
        let mut app = Box::new(App::<T>::new());

        if _has_repository
        {
            let Some(ref mut _i_repository) = self._i_repository else { todo!() };
            app._i_repository = Some(_i_repository.clone_obj());
        }
        return app;
    }
}