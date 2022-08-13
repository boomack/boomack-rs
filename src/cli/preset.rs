use clap::{Args, Subcommand};
use serde::Serialize;
use boomack::client::preset::{
    get_preset_ids_request,
    get_preset_request,
    set_preset_request,
    delete_preset_request,
};
use super::structs::load_structure;
use super::{CliConfig, run_request};

#[derive(Args, Serialize)]
pub struct PresetCommandArguments {
    #[clap(subcommand)]
    command: Option<PresetSubCommands>,
}

#[derive(Subcommand, Serialize)]
pub enum PresetSubCommands {
    #[clap(name = "ls", about = "List all presets")]
    List,

    #[clap(about = "Get a preset")]
    Get(PresetIdArguments),

    #[clap(about = "Create a new preset")]
    Add(PresetUpdateArguments),

    #[clap(about = "Update a preset")]
    Set(PresetUpdateArguments),

    #[clap(alias = "rm", about = "Delete a preset")]
    Delete(PresetIdArguments),
}

#[derive(Args, Serialize)]
pub struct PresetIdArguments {
    #[clap(value_name = "PRESET_ID",
        help = "The ID of the preset")]
    panel_id: String,
}

#[derive(Args, Serialize)]
pub struct PresetUpdateArguments {
    #[clap(value_name = "PRESET_ID",
        help = "The ID of the preset")]
    panel_id: String,

    #[clap(value_name = "PRESET",
        help = "A YAML/JSON encoded display options map, a path to a YAML/JSON file, or 'STDIN'")]
    options: String,
}

