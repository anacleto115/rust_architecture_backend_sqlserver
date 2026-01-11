use crate::_i_configuration::IConfiguration;

pub struct Configuration
{
    
}

impl Configuration
{
    pub fn new() -> Self 
    {
        return Self { };
    }
}

impl IConfiguration for Configuration
{
    fn get(&mut self, _key: String) -> String
    {
        return "Driver={ODBC Driver 17 for SQL Server};Server=localhost;Database=db_persons;UID=SA;PWD=*****;".to_string();
    }

    fn clone_obj(&mut self) -> Box<dyn IConfiguration>
    {
        return Box::new(Configuration::new());
    }
}