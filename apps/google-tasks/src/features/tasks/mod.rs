//! To-dos in Google Tasks: add, complete, undo, preview, and the task lists for the default
//! list setting.

mod complete_task_use_case;
mod create_task_use_case;
mod read_task_lists_use_case;
mod task_action_model;
mod task_body_mapper;
mod task_list_policy;
mod task_payload_validator;
mod task_preview_mapper;
mod tasks_handler;
mod undo_task_use_case;

pub use tasks_handler::GoogleTasksPlugin;
