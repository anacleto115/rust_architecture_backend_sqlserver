use crate::_i_application::IApplication;
use crate::_i_factory::IFactory;
use crate::_dictionary::Dictionary;

pub struct FactoryApplication
{
    
}

static mut INSTANCE: Option<Box<dyn IFactory<dyn IApplication>>> = None;

impl FactoryApplication
{
    pub fn set(_instance: Option<Box<dyn IFactory<dyn IApplication>>>)
    {
        unsafe 
        {
            INSTANCE = _instance;
        }
    }

    pub fn get(mut _data: &mut Dictionary) -> Option<Box<dyn IApplication>> 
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