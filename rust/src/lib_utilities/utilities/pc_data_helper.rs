#[derive(Debug)]
pub struct PCDataHelper
{
    
}

impl PCDataHelper 
{
    pub fn version_so() -> String { return "Windows".to_string(); }
    pub fn ip_pc() -> String { return "127.0.0.1".to_string(); }
    pub fn domain_user() -> String { return "./User".to_string(); }
    pub fn user_pc() -> String { return "Dev1".to_string(); }
    pub fn name_pc() -> String { return "Dev".to_string(); }
}