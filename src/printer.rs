use crate::process_utils;

pub fn print_processes(processes: &[process_utils::ProcessInfo]) {
    println!("PID    CPU    MEM(KB)   STATE    COMMAND");
    for process in processes {
        println!(
            "{}    {}    {}     {}     {}",
            process.pid, process.cpu_percent, process.memory_kb, process.state, process.command
        );
    }
}

pub fn print_processes_refs(processes: &[&process_utils::ProcessInfo]) {
    println!("PID    CPU    MEM(KB)   STATE    COMMAND");
    for process in processes {
        println!(
            "{}    {}    {}     {}     {}",
            process.pid, process.cpu_percent, process.memory_kb, process.state, process.command
        );
    }
}
