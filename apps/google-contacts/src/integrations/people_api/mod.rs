//! The Google People API (`people.googleapis.com`): contact search, add and delete.

mod people_api_client;
mod people_api_contract;
mod people_api_mapper;

pub use people_api_client::{PeopleApi, KEY_DATA};
