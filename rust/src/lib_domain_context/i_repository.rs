use crate::_dictionary::Dictionary;

pub trait IRepository
{
    fn select(&mut self, _data: Dictionary) -> Dictionary;
    fn insert(&mut self, _data: Dictionary) -> Dictionary;
    fn update(&mut self, _data: Dictionary) -> Dictionary;
    fn delete(&mut self, _data: Dictionary) -> Dictionary;

    fn clone_obj(&mut self) -> Box<dyn IRepository>;
}