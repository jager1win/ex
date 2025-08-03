use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use nix::unistd::Pid;
use nix::sys::signal::{kill, Signal};

/// run parallel processes with linux commands & kill after using Ctrl+C
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: {} \"<command1>\" \"<command2>\" ...", std::env::args().next().unwrap());
        std::process::exit(1);
    }

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    // set handler Ctrl+C
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
        println!("\nReceived interrupt signal, shutting down...");
    })?;

    let mut children = Vec::new();

    // Run all processes
    for cmd in &args {
        println!("[+] Starting: {cmd}");
        
        let child = Command::new("sh")
            .arg("-c")
            .arg(cmd)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()?;

        children.push(child);
    }

    println!("[~] All processes started. Press Ctrl+C to stop.");

    // waiting end all proc
    let mut pids: Vec<Pid> = children.iter().map(|c| Pid::from_raw(c.id() as i32)).collect();
    
    while running.load(Ordering::SeqCst) && !pids.is_empty() {
        // check end proc
        pids.retain(|&pid| {
            match kill(pid, None) {  // send signal 0 for cheking
                Ok(_) => true,  // process is work
                Err(_) => {
                    println!("[-] Process {pid} exited");
                    false
                }
            }
        });

        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    // Ctrl+C  - kill all
    if !running.load(Ordering::SeqCst) {
        println!("[~] Killing remaining processes...");
        for pid in pids {
            if let Err(e) = kill(pid, Signal::SIGTERM) {
                eprintln!("[!] Failed to kill process {pid}: {e}");
            } else {
                println!("[-] Killed process {pid}");
            }
        }
    }

    println!("[✓] All processes terminated");
    Ok(())
}