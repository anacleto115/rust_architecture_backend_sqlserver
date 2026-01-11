#[derive(Copy, Clone)]
pub enum SqlDbType
{
    Int, 
    Long,
    NVarChar, 
    DateTime, 
    Bit,
}

#[derive(Copy, Clone)]
pub enum ParameterDirection
{
    Input, 
    Output,
    InputOutput,  
}

pub struct Parameters 
{
    pub _name: String,
    pub _type: SqlDbType,
    pub _value: String,
    pub _direction: ParameterDirection,
}

impl Parameters 
{
    pub fn new(p_name: String, p_type: SqlDbType, p_value: String) -> Self 
    {
        return Parameters 
        { 
            _name: p_name,
            _type: p_type,
            _value: p_value,
            _direction: ParameterDirection::Input,
        };
    }
    
    pub fn new1(p_name: String, p_type: SqlDbType, p_value: String, p_direction: ParameterDirection) -> Self 
    {
        return Parameters 
        { 
            _name: p_name,
            _type: p_type,
            _value: p_value,
            _direction: p_direction,
        };
    }

    pub fn get_name(&mut self) -> String { return self._name.clone(); }
    pub fn set_name(&mut self, _v: String) { self._name = _v; }

    pub fn get_type(&mut self) -> SqlDbType { return self._type; }
    pub fn set_type(&mut self, _v: SqlDbType) { self._type = _v; }

    pub fn get_value(&mut self) -> String { return self._value.clone(); }
    pub fn set_value(&mut self, _v: String) { self._value = _v; }

    pub fn get_direction(&mut self) -> ParameterDirection { return self._direction; }
    pub fn set_direction(&mut self, _v: ParameterDirection) { self._direction = _v; }
    
    pub fn clone_obj(&mut self) -> Box<Parameters>
    {
        return Box::new(self.clone());
    }
}

impl Clone for Parameters
{
    fn clone(&self) -> Self 
    {
        return Parameters { 
            _name: self._name.clone(),
            _type: self._type,
            _value: self._value.clone(),
            _direction: self._direction,
        };
    }
}