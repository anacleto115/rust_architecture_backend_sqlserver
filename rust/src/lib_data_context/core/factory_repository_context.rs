use crate::_i_repository::IRepository;
use crate::_i_factory::IFactory;
use crate::_dictionary::Dictionary;
use crate::_person_types_repository::PersonTypesRepository;
use crate::_enumerables::Types;

pub struct FactoryRepositoryContext
{
    
}

impl FactoryRepositoryContext
{
    pub fn new() -> Self 
    {
        return Self { };
    }
}

impl IFactory<dyn IRepository> for FactoryRepositoryContext
{
    fn get(&mut self, mut _data: &mut Dictionary) -> Option<Box<dyn IRepository>>
    {
        let _type: Types = _data.get::<Types>("Type").clone();
        match _type
        {
            Types::PersonTypes => return Some(Box::new(PersonTypesRepository::new())),
            _ => return None,
        }
    }
}