#[path = "r_linq_list.rs"] pub mod _r_linq_list;

pub struct RLinq
{
    
}

impl RLinq 
{
    pub fn from<T: Clone + 'static + PartialEq + Default>(p_list: Vec<T>) -> _r_linq_list::RLinqList::<T>
    { 
        return _r_linq_list::RLinqList::new(p_list); 
    }
}