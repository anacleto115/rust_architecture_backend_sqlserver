use crate::_dictionary::Dictionary;
use crate::_i_repository::IRepository;

pub trait IApplication
{
    fn set_repository(&mut self, _data: Option<Box<dyn IRepository>>);
    fn get_repository(&mut self) -> Option<Box<dyn IRepository>>;

    fn select(&mut self, _data: Dictionary) -> Dictionary;
    fn insert(&mut self, _data: Dictionary) -> Dictionary;
    fn update(&mut self, _data: Dictionary) -> Dictionary;
    fn delete(&mut self, _data: Dictionary) -> Dictionary;

    fn clone_obj(&mut self) -> Box<dyn IApplication>;
}