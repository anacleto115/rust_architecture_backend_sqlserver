pub trait IConfiguration
{
    fn get(&mut self, _key: String) -> String;
    
    fn clone_obj(&mut self) -> Box<dyn IConfiguration>;
}