use crate::{
    printer::{self, print_processes_refs},
    process_utils,
};
use std::cmp::{Ordering, Reverse};

pub enum Command {
    List,
    Find(String),
    Kill(u32),
    Info(u32),
    Help,
}

#[derive(Clone)]
pub enum Flags {
    Sort(String),
    Limit(u32),
}

pub struct Args {
    pub command: Command,
    pub flags: Vec<Flags>,
}

impl Args {
    pub fn execute(&self) -> Result<(), String> {
        let source = process_utils::PsSource;
        let mut snapshot = source.list_process()?;
        let mut limit = 10;
        let mut sort_argument = None;
        for flag in self.flags.clone() {
            match flag {
                Flags::Sort(value) => sort_argument = Some(value),
                Flags::Limit(value) => limit = value,
            }
        }
        match &self.command {
            Command::List => {
                match sort_argument {
                    Some(arg) => match arg.as_str() {
                        "cpu" => {
                            snapshot.processes.sort_by(|a, b| {
                                b.cpu_percent
                                    .partial_cmp(&a.cpu_percent)
                                    .unwrap_or(Ordering::Equal)
                            });
                        }
                        "mem" => {
                            snapshot.processes.sort_by_key(|p| Reverse(p.memory_kb));
                        }
                        _ => {}
                    },
                    None => {}
                }
                snapshot.processes.truncate(limit as usize);
                printer::print_processes(&snapshot.processes);
            }
            Command::Info(id) => {
                let process = snapshot.find_process(*id);
                match process {
                    Some(info) => {
                        let process_vec = vec![info];
                        printer::print_processes_refs(&process_vec);
                    }
                    None => panic!("No such process"),
                }
            }
            Command::Find(name) => {
                print_processes_refs(&snapshot.find_by_name(&name));
            }
            Command::Kill(id) => {
                source.kill_process(id)?;
                println!("Succesfully killed process with id: {}", id);
            }
            Command::Help => {
                println!("Usage:");
                println!("  mmon list");
                println!("  mmon list --sort cpu --limit 10");
                println!("  mmon find <name>");
                println!("  mmon info <pid>");
                println!("  mmon kill <pid>");
            }
        }
        Ok(())
    }
}
