#[path = "../../lib_domain_context/i_entities.rs"] pub mod _i_entities;
use crate::_i_entities::IEntities;

#[derive(Default, PartialEq)]
pub struct PersonTypes
{
    _id: i32,
    _name: String,
}

impl PersonTypes
{
    pub fn new() -> Self 
    {
        return Self 
        { 
            _id: 0,
            _name: "".to_string(),
        };
    }

    pub fn get_id(&mut self) -> i32 { return self._id; }
    pub fn set_id(&mut self, _v: i32) { self._id = _v; }

    pub fn get_name(&mut self) -> String { return self._name.clone(); }
    pub fn set_name(&mut self, _v: String) { self._name = _v; }
}

impl Clone for PersonTypes
{
    fn clone(&self) -> Self 
    {
        return PersonTypes { 
            _id: self._id,
            _name: self._name.clone(),
        };
    }
}

impl IEntities<PersonTypes> for PersonTypes
{
    fn get_id(&mut self) -> i32 { return self._id; }

    fn clone_obj(&mut self) -> Box<PersonTypes>
    {
        return Box::new(self.clone());
    }
}