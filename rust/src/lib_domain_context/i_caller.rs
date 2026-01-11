use crate::_i_factory::IFactory;
use crate::_dictionary::Dictionary;

pub trait ICaller
{
    fn execute(&mut self, _data: Dictionary) -> Dictionary;
    fn clone_obj(&mut self) -> Box<dyn ICaller>;
}

pub struct FactoryCaller
{
    
}

static mut INSTANCE: Option<Box<dyn IFactory<dyn ICaller>>> = None;

impl FactoryCaller
{
    pub fn set(_instance: Option<Box<dyn IFactory<dyn ICaller>>>)
    {
        unsafe 
        {
            INSTANCE = _instance;
        }
    }

    pub fn get(mut _data: &mut Dictionary) -> Option<Box<dyn ICaller>> 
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