mod boomack;

use std::process::exit;
use boomack::client::cli::{
    parse_cli_args,
    dispatch_display_command,
};

fn main() {
    let args = parse_cli_args();
    // println!("Args: {:?}", args);

    let status_code = dispatch_display_command(&args);
    if status_code != 0 {
        exit(status_code);
    }
}
