mod boomack;

use std::process::exit;
use boomack::client::structs::pprint_json;
use boomack::client::cli::{
    parse_cli_args,
    dispatch_command,
};
use boomack::client::config::trace;

fn main() {
    let args = parse_cli_args();
    let cfg = args.build_config();
    if cfg.is_verbose() {
        trace(&cfg, &format!("ARGUMENTS: {}", pprint_json(&args)));
        trace(&cfg, &format!("CONFIGURATION: {}", pprint_json(&cfg)));
    }

    let status_code = dispatch_command(&args, &cfg);
    if status_code != 0 {
        trace(&cfg, &format!("Exiting with status {0}", status_code));
        exit(status_code);
    }
}
