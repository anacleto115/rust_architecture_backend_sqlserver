use crate::_dictionary::Dictionary;
use crate::_enumerables::Loading;

pub trait IScreen
{
    fn loading(&mut self, _action: Loading);
    fn move_focus(&mut self);
    fn change(&mut self, _data: Dictionary);

    fn clone_obj(&mut self) -> Box<dyn IScreen>;    
}