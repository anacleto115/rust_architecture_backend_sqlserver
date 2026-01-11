use crate::_dictionary::Dictionary;

pub trait IToken
{
    fn validate(&mut self, _data: &mut Dictionary) -> bool;
    fn authenticate(&mut self, _data: Dictionary) -> String;

    fn clone_obj(&mut self) -> Box<dyn IToken>;
}