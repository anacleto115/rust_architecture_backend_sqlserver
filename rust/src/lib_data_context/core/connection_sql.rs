use crate::_i_connection::IConnection;
use odbc_api::{Cursor, ConnectionOptions, Environment };

pub struct ConnectionSQL 
{
    _environment: Environment,
    _string_connection: String,
}

impl ConnectionSQL 
{
    pub fn new(p_string_connection: String) -> Self 
    {
        return ConnectionSQL
        { 
            _environment: Environment::new().unwrap(),
            _string_connection: p_string_connection,
        };
    }

    fn cursor_to_list(&self, cursor: &mut impl Cursor, size: i32) -> Vec<String> 
    {
        let mut list: Vec<String> = Vec::new();
        let mut buf = Vec::new();        
        loop 
        {
            if let Ok(Some(mut row)) = cursor.next_row() 
            {
                for pos in (1..size+1).step_by(1)
                {
                    let _ = row.get_text(pos.try_into().unwrap(), &mut buf);
                    list.push(String::from_utf8(buf.clone()).unwrap());
                }
                continue;
            }
            break;
        }        
        return list;
    }
}

impl IConnection for ConnectionSQL 
{
    fn open(&mut self)
    {

    }

    fn close(&mut self)
    {

    }

    fn execute(&mut self, _query: String, _size: i32) -> Vec<Vec<String>>
    {
        let mut _connection = self._environment.connect_with_connection_string(
            &self._string_connection, ConnectionOptions::default()).unwrap();
        //let _ = _connection.set_autocommit(false);

        let mut _list: Vec<Vec<String>> = Vec::new();
        if let Some(mut _cursor) = _connection.execute(&_query, (), Some(0)).unwrap()
        {
            let mut buf = Vec::new();
            loop 
            {
                if let Ok(Some(mut _row)) = _cursor.next_row()
                {
                    let mut _temp: Vec<String> = Vec::new();
                    for pos in (1.._size+1).step_by(1)
                    {
                        let _ = _row.get_text(pos.try_into().unwrap(), &mut buf);
                        _temp.push(String::from_utf8(buf.clone()).unwrap());
                    }
                    _list.push(_temp);
                    continue;
                }
                break;
            }
        }
        //let _ = _connection.commit();
        //let _ = _connection.rollback();
        return _list;
    }

    fn execute_nonquery(&mut self, _query: String, _query2: String, _size: i32) -> Vec<String>
    {
        let mut _connection = self._environment.connect_with_connection_string(
            &self._string_connection, ConnectionOptions::default()).unwrap();
        let _ = _connection.set_autocommit(false);
        
        let mut _list: Vec<String> = Vec::new();
        if let Some(mut _cursor) = _connection.execute(&_query, (), Some(0)).unwrap()
        {
            _list = self.cursor_to_list(&mut _cursor, _size);
        }
        if _list.len() == 0 && _query2 != ""
        {
            if let Some(mut _cursor) = _connection.execute(&_query2, (), Some(0)).unwrap()
            {
                _list = self.cursor_to_list(&mut _cursor, _size);
            }
        }
        if _list.len() == 0
        {
            _list.push("1".to_string());
        }
        let _ = _connection.commit(); // commit rollback;
        return _list;
    }
    
    fn clone_obj(&mut self) -> Box<dyn IConnection>
    {
        return Box::new(ConnectionSQL{
            _environment: Environment::new().unwrap(),
            _string_connection: self._string_connection.clone(),
        });
    }
}