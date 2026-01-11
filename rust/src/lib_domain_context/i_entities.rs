pub trait IEntities<T>
{
    fn get_id(&mut self) -> i32;
    fn clone_obj(&mut self) -> Box<T>;
}