use crate::_dictionary::Dictionary;
use crate::_i_application::IApplication;

pub trait IService
{
    fn set_app(&mut self, _data: Option<Box<dyn IApplication>>);
    fn get_app(&mut self) -> Option<Box<dyn IApplication>>;

    fn select(&mut self, _data: Dictionary) -> Dictionary;
    fn insert(&mut self, _data: Dictionary) -> Dictionary;
    fn update(&mut self, _data: Dictionary) -> Dictionary;
    fn delete(&mut self, _data: Dictionary) -> Dictionary;

    fn clone_obj(&mut self) -> Box<dyn IService>;
}