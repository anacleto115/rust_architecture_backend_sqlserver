use crate::_dictionary::Dictionary;
use crate::_enumerables::Types;
use crate::_i_application::IApplication;
use crate::_i_service::IService;
use crate::_i_person_types_service::IPersonTypesService;
use crate::_service_base::ServiceBase;
use crate::_factory_application::FactoryApplication;

pub struct PersonTypesService
{
    _service_base: Box<ServiceBase>,
}

impl PersonTypesService
{
    pub fn new() -> Self 
    {
        return Self
        { 
            _service_base: Box::new(ServiceBase::new()),
        };
    }

    pub fn load(&mut self, mut _data: Dictionary) -> Dictionary
    {
        self._service_base.load(&mut _data);
        _data.add("Type", Box::new(Types::PersonTypes));
        if self._service_base._i_application.is_none()
        {
            self._service_base._i_application = FactoryApplication::get(&mut _data);
        }
        return _data;
    }
}

impl IPersonTypesService for PersonTypesService
{

}

impl IService for PersonTypesService
{
    fn set_app(&mut self, _data: Option<Box<dyn IApplication>>)
    {
        self._service_base._i_application = _data;
    }
    
    fn get_app(&mut self) -> Option<Box<dyn IApplication>>
    {
        if self._service_base._i_application.is_none()
        {
            return None;
        }
        let Some(ref mut _i_application) = self._service_base._i_application else { todo!() };
        return Some(_i_application.clone_obj());
    }

    fn select(&mut self, mut _data: Dictionary) -> Dictionary
    {
        _data = self.load(_data);
        return self._service_base.select(_data); 
    }

    fn insert(&mut self, _data: Dictionary) -> Dictionary
    {
        return _data;
    }

    fn update(&mut self, _data: Dictionary) -> Dictionary
    {
        return _data;
    }

    fn delete(&mut self, _data: Dictionary) -> Dictionary
    {
        return _data;
    }

    fn clone_obj(&mut self) -> Box<dyn IService>
    {
        return Box::new(PersonTypesService 
        { 
            _service_base: Box::new(ServiceBase::new()),
        });
    }
}