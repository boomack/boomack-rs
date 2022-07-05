mod boomack;

use std::process::exit;
// use boomack::client::structs::pprint_json;
use boomack::client::cli::{
    parse_cli_args,
    dispatch_command,
};

fn main() {
    let args = parse_cli_args();
    let cfg = args.build_config();
    // if cfg.is_dry_run() {
    //     println!("Args: {}", pprint_json(&args));
    //     println!("Cfg: {}", pprint_json(&cfg));
    // }

    let status_code = dispatch_command(&args, &cfg);
    if status_code != 0 {
        exit(status_code);
    }
}
