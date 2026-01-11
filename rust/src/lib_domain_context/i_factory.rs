use crate::_dictionary::Dictionary;

pub trait IFactory<T: ?Sized>
{
    fn get(&mut self, _data: &mut Dictionary) -> Option<Box<T>>;
}