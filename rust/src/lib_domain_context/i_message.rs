use crate::_enumerables::Message;

pub trait IMessage
{
    fn show(&mut self, _message: String, _type: Option<Box<Message>>) -> bool;

    fn clone_obj(&mut self) -> Box<dyn IMessage>;
}