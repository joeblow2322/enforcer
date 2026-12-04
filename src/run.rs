use {
    super::{
        cache, rules,
        s::FILE_CONFIG,
        t::{Command, Mode},
    },
    colored::Colorize,
    strum::IntoEnumIterator,
};

pub fn rules(commands: &[Command], mode: Mode) -> bool {
    match mode {
        Mode::Check => _check(commands),
        Mode::Fix => _for_each(commands, _fix),
        Mode::Report => _for_each(commands, _report),
    }
}

pub fn rule(command: Command) -> bool {
    let ret = match command {
        Command::All => _each(&_others()),
        Command::TreeStructure => rules::tree_structure::run(),
        Command::FileSizes => rules::file_sizes::run(),
        Command::Modules => rules::modules::run(),
        Command::Comments => rules::comments::run(),
        Command::Calls => rules::calls::run(),
        Command::ModCount => rules::mod_count::run(),
        Command::CognitiveComplexity => rules::cognitive_complexity::run(),
        Command::DuplicateFns => rules::duplicate_fns::run(),
        Command::DuplicateLogic => rules::duplicate_logic::run(),
        Command::PrivateFnNaming => rules::private_fn_naming::run(),
    };
    if ret || FILE_CONFIG.debug {
        println!();
    }
    ret
}

fn _check(commands: &[Command]) -> bool {
    let Some(any_failed) = cache::unless_unchanged(commands, _each) else {
        _success(" (unchanged since the last pass)");
        return false;
    };
    if !any_failed && !FILE_CONFIG.debug {
        _success("");
    }
    any_failed
}

fn _success(note: &str) {
    println!("{} All rules passed{note}", "[Success]".green().bold());
}

fn _for_each(commands: &[Command], action: fn(Command)) -> bool {
    for command in commands {
        match command {
            Command::All => {
                _for_each(&_others(), action);
            }
            _ => action(*command),
        }
    }
    false
}

fn _fix(command: Command) {
    match command {
        Command::PrivateFnNaming => rules::private_fn_naming::fix(),
        Command::TreeStructure => rules::tree_structure::fix(),
        _ => {}
    }
}

fn _report(command: Command) {
    match command {
        Command::CognitiveComplexity => rules::cognitive_complexity::report(),
        Command::FileSizes => rules::file_sizes::report(),
        Command::ModCount => rules::mod_count::report(),
        Command::Comments => rules::comments::report(),
        _ => {}
    }
}

fn _others() -> Vec<Command> {
    Command::iter()
        .filter(|command| !matches!(command, Command::All))
        .collect()
}

fn _each(commands: &[Command]) -> bool {
    let mut any_failed = false;
    for command in commands {
        if rule(*command) {
            any_failed = true;
        }
    }
    any_failed
}
