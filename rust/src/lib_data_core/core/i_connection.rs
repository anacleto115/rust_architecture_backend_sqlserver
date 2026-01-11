pub trait IConnection
{
    fn open(&mut self);
    fn close(&mut self);
    fn execute(&mut self, _query: String, _size: i32) -> Vec<Vec<String>>;
    fn execute_nonquery(&mut self, _query: String, _query2: String, _size: i32) -> Vec<String>;

    fn clone_obj(&mut self) -> Box<dyn IConnection>;
}