use crate::_i_repository::IRepository;
use crate::_i_factory::IFactory;
use crate::_dictionary::Dictionary;

pub struct FactoryRepository
{
    
}

static mut INSTANCE: Option<Box<dyn IFactory<dyn IRepository>>> = None;

impl FactoryRepository
{
    pub fn set(_instance: Option<Box<dyn IFactory<dyn IRepository>>>)
    {
        unsafe 
        {
            INSTANCE = _instance;
        }
    }

    pub fn get(mut _data: &mut Dictionary) -> Option<Box<dyn IRepository>> 
    {
        unsafe 
        {
            if (*(&raw mut INSTANCE)).is_none()
            {
                return None;
            }
            let Some(ref mut _factory) = INSTANCE else { todo!() };
            return _factory.get(_data);
        }
    }
}