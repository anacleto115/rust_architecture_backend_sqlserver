use crate::_connection_sql::ConnectionSQL;
use crate::_i_connection::IConnection;
use crate::_parameters::{ Parameters, SqlDbType };
use crate::_i_parser::IParser;
use crate::_dictionary::Dictionary;
use crate::_pc_data_helper::PCDataHelper;

pub struct Repository<T>
{
    pub _parser: Option<Box<dyn IParser<T>>>,
    pub _connection: Option<Box<dyn IConnection>>,
}

impl<T: 'static> Repository<T>
{
    pub fn new() -> Self 
    {
        return Self
        { 
            _parser: None,
            _connection: None,
        };
    }
    
    pub fn load(&mut self, mut _data: &mut Dictionary)
    {
        if !_data.contains_key("Connection")
        {
            self._connection = Some(Box::new(ConnectionSQL::new(
                _data.get::<String>("stringConnection").to_string())));
        }
        else
        {
            let mut _connection = _data.get::<ConnectionSQL>("Connection");
            //self._connection = Some(_connection.clone().clone_obj());
        }

        if _data.contains_key("KeepConnection")
        {
            let Some(ref mut _connection) = self._connection else { todo!() };
            _connection.clone_obj();
            //_data.add("Connection", Box::new(_connection.clone_obj()));
        }
    }

    pub fn get_query(&mut self, query: String, _parameters: Vec<Parameters>) -> String
    {
        let mut response: String = "DECLARE @result INT = 0; EXEC ".to_owned() + &query;

        let mut firts: bool = true;
        for mut item in _parameters 
        {
            if firts
            {
                response = response + " '" +  &item.get_value() + "'";
                firts = false;
                continue;
            }
            response = response + ",'" +  &item.get_value() + "'";
        }
        response = response + ", @result OUT; SELECT @result;";
        return response;
    }

    pub fn execute(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut response: Dictionary = Dictionary::new();
        self.load(&mut _data);

        if self._connection.is_none() || self._parser.is_none() 
        {
            response.add("Error", Box::new("lbNoConfigured"));
            return response;
        }

        let Some(ref mut _connection) = self._connection else { todo!() };
        if !_data.contains_key("Open") || *_data.get::<bool>("Open")
        {
           _connection.open();
        }

        let mut query: String = _data.get::<String>("Procedure").to_string();
        let size: i32 = *(_data.get::<i32>("Size"));
        let mut _parameters: Vec<Parameters> = _data.get::<Vec<Parameters>>("Parameters").clone();
        _parameters.push(
            Parameters::new("create_by".to_string(), SqlDbType::NVarChar, "Services".to_string()));
        _parameters.push(
            Parameters::new("ip".to_string(), SqlDbType::NVarChar, PCDataHelper::ip_pc()));        
        //_parameters.push(
        //    Parameters::new1("result".to_string(), SqlDbType::Int, "0".to_string(), ParameterDirection::InputOutput));

        query = self.get_query(query, _parameters);

        let Some(ref mut _connection) = self._connection else { todo!() };
        let vec = _connection.execute(query, size);

        let Some(ref mut _parser) = self._parser else { todo!() };
        let mut _list: Vec<T> = Vec::new();
        for mut _array in &vec
        {
            _list.push(*_parser.create_entity(_array.clone()));
        }
        response.add("Entities", Box::new(_list));
        response.add("Response", Box::new("OK"));
        
        return response;
    }

    pub fn execute_non_query(&mut self, mut _data: Dictionary) -> Dictionary
    {
        let mut response: Dictionary = Dictionary::new();
        self.load(&mut _data);

        if self._connection.is_none() || self._parser.is_none() 
        {
            response.add("Error", Box::new("lbNoConfigured"));
            return response;
        }

        let Some(ref mut _connection) = self._connection else { todo!() };
        if !_data.contains_key("Open") || *_data.get::<bool>("Open")
        {
           _connection.open();
        }

        let mut query: String = _data.get::<String>("Procedure").to_string();
        let mut query2: String = "".to_string();
        if _data.contains_key("Query")
        {
            query2 = _data.get::<String>("Query").to_string();
        }
        let mut _parameters: Vec<Parameters> = _data.get::<Vec<Parameters>>("Parameters").clone();
        _parameters.push(
            Parameters::new("create_by".to_string(), SqlDbType::NVarChar, "Services".to_string()));
        _parameters.push(
            Parameters::new("ip".to_string(), SqlDbType::NVarChar, PCDataHelper::ip_pc()));        
        //_parameters.push(
        //    Parameters::new1("result".to_string(), SqlDbType::Int, "0".to_string(), ParameterDirection::InputOutput));

        query = self.get_query(query, _parameters);

        let Some(ref mut _connection) = self._connection else { todo!() };
        let vec = _connection.execute_nonquery(query, query2, 1);

        response.add("Result", Box::new(vec[0].clone()));
        response.add("Response", Box::new("OK"));
        return response;
    }

    pub fn clone_obj(&mut self) -> Box<Repository<T>>
    {
        let _has_parser = !self._parser.is_none();
        let _has_connection = !self._connection.is_none();
        let mut repository = Box::new(Repository::<T>::new());

        if _has_parser
        {
            let Some(ref mut _parser) = self._parser else { todo!() };
            repository._parser = Some(_parser.clone_obj());
        }
        if _has_connection
        {
            let Some(ref mut _connection) = self._connection else { todo!() };
            repository._connection = Some(_connection.clone_obj());
        }
        return repository;
    }
}