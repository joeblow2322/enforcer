use {
    enforcer::{
        cache, help, run, sources,
        t::{Command, Mode},
        workspace,
    },
    std::{process, str::FromStr},
};

fn main() {
    let mut args = _args();
    if args.iter().any(|a| _is_help(a)) {
        _exit_help(&args);
    }
    let mode = _mode(&mut args);
    let cached = !_take_flag(&mut args, "--no-cache");
    if !cached {
        cache::disable();
    }
    let picked = workspace::selection(&mut args).unwrap_or_else(|e| _exit_unusable(&e));
    if args.is_empty() {
        _exit_unusable("no rule specified");
    }
    let commands = _commands(&args);
    if let Some(packages) = picked {
        process::exit(workspace::run(&packages, &args, mode, cached));
    }
    sources::require();
    if run::rules(&commands, mode) {
        process::exit(1);
    }
}

fn _mode(args: &mut Vec<String>) -> Mode {
    match (_take_flag(args, "--fix"), _take_flag(args, "--report")) {
        (true, true) => {
            eprintln!("enforcer: use either --fix or --report, not both");
            process::exit(2)
        }
        (true, false) => Mode::Fix,
        (false, true) => Mode::Report,
        (false, false) => Mode::Check,
    }
}

fn _take_flag(args: &mut Vec<String>, flag: &str) -> bool {
    let asked = args.iter().any(|a| a == flag);
    args.retain(|a| a != flag);
    asked
}

fn _commands(args: &[String]) -> Vec<Command> {
    let mut commands = Vec::new();
    for name in args {
        match Command::from_str(name) {
            Ok(command) => commands.push(command),
            Err(_) => _exit_unusable(&format!("unknown rule '{name}'")),
        }
    }
    commands
}

fn _is_help(arg: &str) -> bool {
    matches!(arg, "help" | "--help" | "-h")
}

fn _exit_help(args: &[String]) -> ! {
    let rules: Vec<String> = args.iter().filter(|a| !_is_help(a)).cloned().collect();
    let ok = help::print(&rules);
    process::exit(if ok { 0 } else { 2 })
}

fn _exit_unusable(problem: &str) -> ! {
    eprintln!("enforcer: {problem}");
    eprintln!(
        "usage: cargo enforcer <rule>... [--fix|--report] [--workspace|-p <crate>] [--no-cache]"
    );
    eprintln!("available rules: {}", Command::available());
    process::exit(2)
}

// not-obvious: When invoked as `cargo enforcer <rule>`, cargo injects a leading
// `enforcer` argument, which we skip.
fn _args() -> Vec<String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("enforcer") {
        args.remove(0);
    }
    args
}
