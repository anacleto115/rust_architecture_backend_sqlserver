#[derive(Copy)]
#[derive(Clone)]
#[derive(PartialEq)]
pub enum Types
{
    Home, 
    Persons,
    PersonTypes,
}

#[derive(Copy)]
#[derive(Clone)]
#[derive(PartialEq)]
pub enum Architecture
{
    StandAlone, 
    Services,  
}

#[derive(Copy)]
#[derive(Clone)]
#[derive(PartialEq)]
pub enum Message
{
    MESSAGE, 
    QUESTION,  
}

#[derive(Copy)]
#[derive(Clone)]
#[derive(PartialEq)]
pub enum Loading
{
    ADD, 
    REMOVE,
}

#[derive(Copy)]
#[derive(Clone)]
#[derive(PartialEq)]
pub enum Action
{
    OPEN, 
    CLOSE,
}