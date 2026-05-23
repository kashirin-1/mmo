use std::process;

pub struct ProcessInfo {
    pub pid: u32,
    pub memory_kb: u64,
    pub cpu_percent: f32,
    pub state: String,
    pub command: String,
}

pub struct PsSource;

pub struct ProcessSnapshot {
    pub processes: Vec<ProcessInfo>,
}

impl ProcessSnapshot {
    pub fn find_process(&self, pid: u32) -> Option<&ProcessInfo> {
        self.processes.iter().find(|p| p.pid == pid)
    }
    pub fn find_by_name(&self, name: &str) -> Vec<&ProcessInfo> {
        self.processes
            .iter()
            .filter(|p| p.command.contains(name))
            .collect()
    }
}

impl PsSource {
    pub fn list_process(&self) -> Result<ProcessSnapshot, String> {
        let output = process::Command::new("ps")
            .args(["-axo", "pid=,rss=,pcpu=,stat=,comm="])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(error.to_string());
        }
        let text = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
        let mut processes = Vec::new();
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 5 {
                continue;
            }
            let pid = parts[0].parse::<u32>().unwrap_or(0);
            let memory_kb = parts[1].parse::<u64>().unwrap_or(0);
            let cpu_percent = parts[2].parse::<f32>().unwrap_or(0.0);
            let state = parts[3].to_string();
            let command = parts[4..].join(" ");
            processes.push(ProcessInfo {
                pid,
                memory_kb,
                cpu_percent,
                state,
                command,
            });
        }
        Ok(ProcessSnapshot { processes })
    }
    pub fn kill_process(&self, pid: &u32) -> Result<(), String> {
        if *pid == 0 {
            return Err("pid cannot be 0".to_string());
        }
        let output = process::Command::new("kill")
            .arg(pid.to_string())
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            Err(error.to_string())
        }
    }
}
