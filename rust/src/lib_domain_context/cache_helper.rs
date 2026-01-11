#[path = "dictionary.rs"] pub mod _dictionary;
use _dictionary::Dictionary;
use std::any::Any;

pub struct CacheHelper
{
    
}

static mut INSTANCE: Option<Box<Dictionary>> = None;

impl CacheHelper
{
    pub fn add(_key: &str, _value: Box<dyn Any>) 
    {
        CacheHelper::create_instance(None);
        unsafe 
        {
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            _instance.add(_key, _value);
        }
    }

    pub fn create_instance(_instance: Option<Box<Dictionary>>)
    {
        unsafe 
        {
            if !(*(&raw mut INSTANCE)).is_none()
            {
                return;
            }
            if !_instance.is_none()
            {
                INSTANCE = _instance;
            }
            else if (*(&raw mut INSTANCE)).is_none()
            {
                INSTANCE = Some(Box::new(Dictionary::new()));
            }
        }
    }

    pub fn contains(_key: &str) -> bool
    {
        CacheHelper::create_instance(None);
        unsafe 
        {
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            return _instance.contains_key(_key);
        }
    }

    pub fn remove(_key: &str)
    {
        CacheHelper::create_instance(None);
        unsafe 
        {
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            _instance.remove(_key);
        }
    }

    pub fn get<T: 'static>(_key: &str) -> &T
    {
        CacheHelper::create_instance(None);
        unsafe 
        {
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            return _instance.get(_key);
        }
    }

    pub fn get_copy<T: 'static>(_key: &str) -> T where T: Copy
    {
        CacheHelper::create_instance(None);
        unsafe 
        {
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            return _instance.get_copy(_key);
        }
    }

    pub fn get_mut<T: 'static>(_key: &str) -> &mut T
    {
        CacheHelper::create_instance(None);
        unsafe 
        {
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            return _instance.get_mut(_key);
        }
    }

    pub fn get_option(_key: &str) -> Option<&Box<dyn Any>>
    {
        CacheHelper::create_instance(None);
        unsafe 
        {
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            return _instance.get_option(_key);
        }
    }
}