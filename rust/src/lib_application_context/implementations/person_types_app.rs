use crate::_person_types::PersonTypes;
use crate::_app::App;
use crate::_dictionary::Dictionary;
use crate::_i_application::IApplication;
use crate::_i_repository::IRepository;
use crate::_i_person_types_app::IPersonTypesApp;
use crate::_person_types_parser::PersonTypesParser;
use crate::_factory_repository::FactoryRepository;

pub struct PersonTypesApp
{
    _app: Box<App<PersonTypes>>,
}

impl PersonTypesApp
{
    pub fn new() -> Self 
    {
        let mut app = Box::new(App::<PersonTypes>::new());
        app._parser = Some(Box::new(PersonTypesParser::new()));
        return Self
        { 
            _app: app,
        };
    }
    
    pub fn load(&mut self, mut _data: Dictionary) -> Dictionary
    {
        self._app.load(&mut _data);
        if !_data.contains_key("IRepository")
        {
            self._app._i_repository = FactoryRepository::get(&mut _data);
        }
        return _data;
    }
}

impl IPersonTypesApp for PersonTypesApp
{

}

impl IApplication for PersonTypesApp
{
    fn set_repository(&mut self, _data: Option<Box<dyn IRepository>>)
    {
        self._app._i_repository = _data;
    }
    
    fn get_repository(&mut self) -> Option<Box<dyn IRepository>>
    {
        if self._app._i_repository.is_none()
        {
            return None;
        }
        let Some(ref mut _i_repository) = self._app._i_repository else { todo!() };
        return Some(_i_repository.clone_obj());
    }

    fn select(&mut self, mut _data: Dictionary) -> Dictionary
    {
        _data = self.load(_data);
        return self._app.select(_data); 
    }

    fn insert(&mut self, mut _data: Dictionary) -> Dictionary
    {
        _data = self.load(_data);
        return self._app.insert(_data);  
    }

    fn update(&mut self, mut _data: Dictionary) -> Dictionary
    {
        _data = self.load(_data);
        return self._app.update(_data); 
    }

    fn delete(&mut self, mut _data: Dictionary) -> Dictionary
    {
        _data = self.load(_data);
        return self._app.delete(_data); 
    }
    
    fn clone_obj(&mut self) -> Box<dyn IApplication>
    {
        let mut app = Box::new(App::<PersonTypes>::new());
        app._parser = Some(Box::new(PersonTypesParser::new()));

        return Box::new(PersonTypesApp 
        { 
            _app: app,
        });
    }
}