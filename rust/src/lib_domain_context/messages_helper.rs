use crate::_enumerables::Message;
use crate::_i_message::IMessage;

pub struct MessagesHelper
{
    
}

static mut INSTANCE: Option<Box<dyn IMessage>> = None;

impl MessagesHelper
{
    pub fn set(_instance: Option<Box<dyn IMessage>>)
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
        }
    }

    pub fn show(_message: String, _type: Option<Box<Message>>) -> bool
    {
        unsafe 
        {
            if (*(&raw mut INSTANCE)).is_none()
            {
                return false;
            }
            let Some(ref mut _instance) = INSTANCE else { todo!() };
            return _instance.show(_message, _type);
        }
    }
}