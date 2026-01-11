use crate::_i_application::IApplication;
use crate::_i_factory::IFactory;
use crate::_dictionary::Dictionary;
use crate::_person_types_app::PersonTypesApp;
use crate::_enumerables::Types;

pub struct FactoryApplicationContext
{
    
}

impl FactoryApplicationContext
{
    pub fn new() -> Self 
    {
        return Self { };
    }
}

impl IFactory<dyn IApplication> for FactoryApplicationContext
{
    fn get(&mut self, mut _data: &mut Dictionary) -> Option<Box<dyn IApplication>>
    {
        let _type: Types = _data.get::<Types>("Type").clone();
        match _type
        {
            Types::PersonTypes => return Some(Box::new(PersonTypesApp::new())),
            _ => return None,
        }
    }
}