use clap::{Args, Subcommand};
use serde::Serialize;
use boomack::client::actions::{
    get_action_ids_request,
    get_action_request,
    set_action_request,
    delete_action_request,
};
use super::structs::load_structure;
use super::{CliConfig, run_request};

#[derive(Args, Serialize)]
pub struct ActionCommandArguments {
    #[clap(subcommand)]
    command: Option<ActionSubCommands>,
}

#[derive(Subcommand, Serialize)]
pub enum ActionSubCommands {
    #[clap(name = "ls", about = "List all actions")]
    List,

    #[clap(about = "Get an action")]
    Get(ActionIdArguments),

    #[clap(about = "Create a new action")]
    Add(ActionUpdateArguments),

    #[clap(about = "Update an action")]
    Set(ActionUpdateArguments),

    #[clap(alias = "rm", about = "Delete an action")]
    Delete(ActionIdArguments),
}

#[derive(Args, Serialize)]
pub struct ActionIdArguments {
    #[clap(value_name = "ACTION_ID",
        help = "The ID of the action")]
    action_id: String,
}

#[derive(Args, Serialize)]
pub struct ActionUpdateArguments {
    #[clap(value_name = "ACTION_ID",
        help = "The ID of the action")]
    action_id: String,

    #[clap(value_name = "ACTION",
        help = "A YAML/JSON encoded action, a path to a YAML/JSON file, or 'STDIN'")]
    options: String,
}

pub fn dispatch_action_command(cfg: &CliConfig, args: &ActionCommandArguments) -> i32 {
    let mut stdin_consumed = false;
    let request = if let Some(sub_command) = &args.command {
        match sub_command {
            ActionSubCommands::List => get_action_ids_request(),
            ActionSubCommands::Get(args) => get_action_request(&args.action_id),
            ActionSubCommands::Add(args) => set_action_request(&args.action_id,
                load_structure(&args.options, true, &mut stdin_consumed)),
            ActionSubCommands::Set(args) => set_action_request(&args.action_id,
                load_structure(&args.options, true, &mut stdin_consumed)),
            ActionSubCommands::Delete(args) => delete_action_request(&args.action_id),
        }
    } else {
        get_action_ids_request()
    };
    run_request(cfg, request)
}