use core::panic;
use std::env;

mod commands;
mod printer;
mod process_utils;

fn parse_args(args: Vec<String>) -> commands::Args {
    let mut command = commands::Command::Help;
    let mut flags = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "list" => {
                command = commands::Command::List;
            }
            "find" => {
                if i + 1 < args.len() {
                    command = commands::Command::Find(args[i + 1].to_string());
                } else {
                    panic!("need process name");
                }
                i += 1;
            }
            "kill" => {
                if i + 1 < args.len() {
                    command = commands::Command::Kill(
                        args[i + 1].parse::<u32>().expect("pid must be an number"),
                    );
                } else {
                    panic!();
                }
                i += 1;
            }
            "info" => {
                if i + 1 < args.len() {
                    command = commands::Command::Info(
                        args[i + 1].parse::<u32>().expect("pid must be an number"),
                    );
                } else {
                    panic!();
                }
                i += 1;
            }
            "--sort" => {
                if i + 1 < args.len() {
                    flags.push(commands::Flags::Sort(args[i + 1].to_string()));
                } else {
                    panic!();
                }
                i += 1;
            }
            "--limit" => {
                if i + 1 < args.len() {
                    flags.push(commands::Flags::Limit(
                        args[i + 1].parse::<u32>().unwrap_or(0),
                    ));
                } else {
                    panic!();
                }
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    commands::Args { command, flags }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let command_args = parse_args(args);
    if let Err(error) = command_args.execute() {
        println!("error: {}", error);
    }
}
