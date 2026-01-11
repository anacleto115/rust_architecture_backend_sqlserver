#[path = "../../lib_domain_entities/models/person_types.rs"] pub mod _person_types;
#[path = "../../lib_domain_context/i_parser.rs"] pub mod _i_parser;
use crate::_person_types::PersonTypes;
use crate::_i_parser::IParser;
use std::collections::HashMap;

pub struct PersonTypesParser
{

}

impl PersonTypesParser
{
    pub fn new() -> Self 
    {
        return Self { };
    }
}

impl IParser<PersonTypes> for PersonTypesParser
{
    fn create_entity(&mut self, mut _array: Vec<String>) -> Box<PersonTypes>
    {
        let mut entity = Box::new(PersonTypes::new());

        entity.set_id(_array[0].parse::<i32>().unwrap());
        entity.set_name(_array[1].clone());
        
        return entity;
    }

    fn to_entity(&mut self, _data: HashMap<String, String>) -> Box<PersonTypes>
    {
        let mut entity: Box<PersonTypes> = Box::new(PersonTypes::new());
        if _data.is_empty()
        {
            return entity;
        }

        entity.set_id(_data.get("Id").unwrap().to_string().parse::<i32>().unwrap());
        if _data.contains_key("Name")
        {
            entity.set_name(_data.get("Name").unwrap().to_string());
        }
        return entity;
    }
    
    fn to_dictionary(&mut self, mut _entity: Option<Box<PersonTypes>>) -> HashMap<String, String>
    {
        let mut _data: HashMap<String, String> = HashMap::new();
        if _entity.is_none()
        {
            return _data;
        }
        let Some(ref mut entity) = _entity else { todo!() };

        _data.insert("Id".to_string(), entity.get_id().to_string());
        if entity.get_name() != ""
        {
            _data.insert("Name".to_string(), entity.get_name());
        }
        return _data;
    }
    
    fn validate(&mut self, mut _entity: Option<Box<PersonTypes>>) -> bool
    {
        if _entity.is_none()
        {
            return false;
        }

        let Some(ref mut entity) = _entity else { todo!() };
        if entity.get_name() == ""
        {
            return false;
        }
        return true;
    }

    fn clone_obj(&mut self) -> Box<dyn IParser<PersonTypes>>
    {
        return Box::new(PersonTypesParser { });
    }
}