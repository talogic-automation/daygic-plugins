//! Checks JSON against a JSON Schema itself. The types generated with typify do not check every
//! rule of a schema (such as `minItems`), so each validator of the contract uses this first.

mod json_schema_validator;

pub use json_schema_validator::check_against;
