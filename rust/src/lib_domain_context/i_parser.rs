use std::collections::HashMap;

pub trait IParser<T>
{
    fn create_entity(&mut self, _array: Vec<String>) -> Box<T>;
    fn to_entity(&mut self, _data: HashMap<String, String>) -> Box<T>;
    fn to_dictionary(&mut self, _entity: Option<Box<T>>) -> HashMap<String, String>;
    fn validate(&mut self, _entity: Option<Box<T>>) -> bool;

    fn clone_obj(&mut self) -> Box<dyn IParser<T>>;
}