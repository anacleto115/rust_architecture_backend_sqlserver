#[path = "../../lib_domain_entities/models/person_types.rs"] pub mod _person_types;
#[path = "../../lib_domain_context/service_data.rs"] pub mod _service_data;
#[path = "../../lib_domain_context/i_parser.rs"] pub mod _i_parser;
#[path = "../../lib_domain_context/i_entities.rs"] pub mod _i_entities;
#[path = "../../lib_domain_context/dictionary.rs"] pub mod _dictionary;
#[path = "../../lib_domain_context/i_configuration.rs"] pub mod _i_configuration;
#[path = "../../lib_domain_context/i_factory.rs"] pub mod _i_factory;
#[path = "../../lib_domain_context/i_repository.rs"] pub mod _i_repository;
#[path = "../../lib_domain_context/i_application.rs"] pub mod _i_application;
#[path = "../../lib_domain_context/i_service.rs"] pub mod _i_service;
#[path = "../../lib_domain_context/enumerables.rs"] pub mod _enumerables;
#[path = "../../lib_infrastructure/implementations/person_types_parser.rs"] pub mod _person_types_parser;
#[path = "../../lib_utilities/utilities/json_helper.rs"] pub mod _json_helper;
#[path = "../../lib_utilities/utilities/pc_data_helper.rs"] pub mod _pc_data_helper;
#[path = "../../lib_utilities/utilities/convertions_helper.rs"] pub mod _convertions_helper;
#[path = "../../lib_data_core/core/i_connection.rs"] pub mod _i_connection;
#[path = "../../lib_data_core/core/parameters.rs"] pub mod _parameters;
#[path = "../../lib_data_core/core/factory_repository.rs"] pub mod _factory_repository;
#[path = "../../lib_data_core/interfaces/i_person_types_repository.rs"] pub mod _i_person_types_repository;
#[path = "../../lib_data_context/core/connection_sql.rs"] pub mod _connection_sql;
#[path = "../../lib_data_context/core/repository.rs"] pub mod _repository;
#[path = "../../lib_data_context/core/factory_repository_context.rs"] pub mod _factory_repository_context;
#[path = "../../lib_data_context/implementations/person_types_repository.rs"] pub mod _person_types_repository;
#[path = "../../lib_application_core/core/factory_application.rs"] pub mod _factory_application;
#[path = "../../lib_application_core/interfaces/i_person_types_app.rs"] pub mod _i_person_types_app;
#[path = "../../lib_application_context/core/app.rs"] pub mod _app;
#[path = "../../lib_application_context/core/factory_application_context.rs"] pub mod _factory_application_context;
#[path = "../../lib_application_context/implementations/person_types_app.rs"] pub mod _person_types_app;
#[path = "../../lib_service_core/core/i_token.rs"] pub mod _i_token;
#[path = "../../lib_service_core/interfaces/i_person_types_service.rs"] pub mod _i_person_types_service;
#[path = "../../lib_service_core/interfaces/i_persons_service.rs"] pub mod _i_persons_service;
#[path = "core/service_base.rs"] pub mod _service_base;
#[path = "implementations/token_service.rs"] pub mod _token_service;
#[path = "implementations/person_types_service.rs"] pub mod _person_types_service;
#[path = "configuration.rs"] pub mod _configuration;
use crate::_i_token::IToken;
use crate::_i_service::IService;
use crate::_token_service::TokenService;
use crate::_person_types_service::PersonTypesService;
use crate::_dictionary::Dictionary;
use actix_web::{get, post, App, HttpServer, Responder, HttpResponse};

#[get("/")]
async fn index() -> impl Responder 
{
    HttpResponse::Ok().body("")
}

#[post("/Token/Authenticate")]
async fn token_authenticate(body: String) -> impl Responder 
{
    let mut _data = Dictionary::from_json(json::parse(&body).unwrap());
    let mut _service = TokenService::new();
    HttpResponse::Ok().body(_service.authenticate(_data))
}

#[post("/PersonTypes/Select")]
async fn person_types_select(body: String) -> impl Responder 
{
    let mut _data = Dictionary::from_json(json::parse(&body).unwrap());
    let mut _service = PersonTypesService::new();
    let mut _response: Dictionary = _service.select(_data);	
    HttpResponse::Ok().body(_response.to_json().dump())
}

#[actix_web::main]
async fn main() -> std::io::Result<()> 
{
    HttpServer::new(|| { 
        App::new()
            .service(index)
            .service(token_authenticate)
            .service(person_types_select)
    }).bind("127.0.0.1:8085")?.run().await
}