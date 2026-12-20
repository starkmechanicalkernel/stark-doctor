//! Stark Doctor — one command that checks a Mac or Linux machine and explains, in plain English,
//! what is wrong and how to fix it.
//! Copyright 2026 Stark Mechanical Kernel (StarkMK). Apache License 2.0; see LICENSE and NOTICE.

mod check;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

use check::{Finding, Status};
use clap::Parser;
use serde::Serialize;
use std::io::IsTerminal;

#[derive(Parser)]
#[command(name = "stark-doctor", version, about = "Checks this computer and explains what to fix, in plain English. By StarkMK.")]
struct Cli {
    /// Print the report as JSON (for tickets, scripts and monitoring).
    #[arg(long)]
    json: bool,
    /// Skip slow checks (looking for updates).
    #[arg(long)]
    quick: bool,
    /// Only show problems (warnings and failures).
    #[arg(long)]
    problems: bool,
    /// No colours.
    #[arg(long)]
    no_color: bool,
}

#[derive(Serialize)]
struct Report {
    tool: &'static str,
    version: &'static str,
    host: String,
    user: String,
    checked_at: u64,
    summary: Summary,
    findings: Vec<Finding>,
}

#[derive(Serialize, Default)]
struct Summary {
    ok: usize,
    warn: usize,
    fail: usize,
    info: usize,
    skip: usize,
    verdict: &'static str,
}

fn platform_checks(quick: bool) -> Vec<Box<dyn FnOnce() -> Vec<Finding> + Send>> {
    #[cfg(target_os = "macos")]
    return macos::checks(quick);
    #[cfg(target_os = "linux")]
    return linux::checks(quick);
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = quick;
        vec![Box::new(|| vec![check::Finding::new("system.os", "System", "Computer", Status::Skip, "Stark Doctor supports macOS and Linux.")])]
    }
}

const AREAS: [&str; 7] = ["System", "Security", "Storage", "Updates", "Network", "Accounts", "Health"];

fn main() {
    let cli = Cli::parse();
    let color = !cli.no_color && !cli.json && std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    if !cli.json && std::io::stderr().is_terminal() {
        eprintln!("Checking this computer{}…", if cli.quick { "" } else { " (looking for updates can take a minute; --quick skips it)" });
    }

    // Run every check at the same time; slow ones (updates) do not hold up the rest.
    let handles: Vec<_> = platform_checks(cli.quick).into_iter().map(std::thread::spawn).collect();
    let mut findings: Vec<Finding> = handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect();
    findings.sort_by_key(|f| AREAS.iter().position(|a| *a == f.area).unwrap_or(99)); // stable: keeps check order within an area

    let mut s = Summary::default();
    for f in &findings {
        match f.status {
            Status::Ok => s.ok += 1,
            Status::Warn => s.warn += 1,
            Status::Fail => s.fail += 1,
            Status::Info => s.info += 1,
            Status::Skip => s.skip += 1,
        }
    }
    s.verdict = if s.fail > 0 { "needs attention" } else if s.warn > 0 { "mostly fine" } else { "healthy" };
    let exit = if s.fail > 0 { 2 } else if s.warn > 0 { 1 } else { 0 };

    let host = check::run("hostname", &[], 5).stdout.trim().to_string();
    let user = std::env::var("USER").unwrap_or_default();
    if cli.json {
        let report = Report {
            tool: "stark-doctor",
            version: env!("CARGO_PKG_VERSION"),
            host,
            user,
            checked_at: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            summary: s,
            findings: findings.into_iter().filter(|f| !cli.problems || f.status >= Status::Warn).collect(),
        };
        println!("{}", serde_json::to_string_pretty(&report).expect("json"));
        std::process::exit(exit);
    }

    let paint = |code: &str, text: &str| if color { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() };
    println!();
    println!("{}  {}", paint("1", "Stark Doctor"), paint("2", &format!("{host} · {user}")));
    let mut area = "";
    for f in findings.iter().filter(|f| !cli.problems || f.status >= Status::Warn) {
        if f.area != area {
            area = f.area;
            println!("\n{}", paint("1", area));
        }
        let sym = match f.status {
            Status::Ok => paint("32", f.status.symbol()),
            Status::Warn => paint("33", f.status.symbol()),
            Status::Fail => paint("31", f.status.symbol()),
            _ => paint("2", f.status.symbol()),
        };
        println!("  {sym} {:<30} {}", f.title, f.detail);
        if !f.fix.is_empty() && f.status >= Status::Warn {
            println!("    {} {}", paint("2", "→"), f.fix);
        }
    }
    let verdict = match exit {
        0 => paint("32", "Healthy."),
        1 => paint("33", &format!("Mostly fine: {} thing(s) to look at.", s.warn)),
        _ => paint("31", &format!("Needs attention: {} problem(s), {} warning(s).", s.fail, s.warn)),
    };
    println!("\n{verdict}  {}\n", paint("2", &format!("{} ok · {} warnings · {} problems", s.ok, s.warn, s.fail)));
    std::process::exit(exit);
}
