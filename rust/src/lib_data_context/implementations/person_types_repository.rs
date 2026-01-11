use crate::_person_types::PersonTypes;
use crate::_repository::Repository;
use crate::_dictionary::Dictionary;
use crate::_i_repository::IRepository;
use crate::_i_person_types_repository::IPersonTypesRepository;
use crate::_person_types_parser::PersonTypesParser;
use crate::_parameters::{ Parameters };

pub struct PersonTypesRepository
{
    _repository: Box<Repository<PersonTypes>>,
}

impl PersonTypesRepository
{
    pub fn new() -> Self 
    {
        let mut repository = Box::new(Repository::<PersonTypes>::new());
        repository._parser = Some(Box::new(PersonTypesParser::new()));

        return Self
        { 
            _repository: repository,
        };
    }
}

impl IPersonTypesRepository for PersonTypesRepository
{

}

impl IRepository for PersonTypesRepository
{
    fn select(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response: Dictionary = Dictionary::new();
        let mut _parameters: Vec<Parameters> = Vec::new();

        _data.add("Procedure", Box::new("sp_select_per_types".to_string()));
        _data.add("Size", Box::new(2));
        _data.add("Parameters", Box::new(_parameters));

        _response = self._repository.execute(_data);
        if _response.contains_key("Error")
        {
            return _response;
        }
        _response.add("Response", Box::new("OK"));
        return _response;
    }

    fn insert(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response: Dictionary = Dictionary::new();
        _response.add("Error", Box::new("NotImplemented"));
        return _response;
    }
    
    fn update(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response: Dictionary = Dictionary::new();
        _response.add("Error", Box::new("NotImplemented"));
        return _response;
    }
    
    fn delete(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut _response: Dictionary = Dictionary::new();
        _response.add("Error", Box::new("NotImplemented"));
        return _response;
    }
    
    fn clone_obj(&mut self) -> Box<dyn IRepository>
    {
        let mut repository = Box::new(Repository::<PersonTypes>::new());
        repository._parser = Some(Box::new(PersonTypesParser::new()));

        return Box::new(PersonTypesRepository 
        { 
            _repository: repository,
        });
    }
}