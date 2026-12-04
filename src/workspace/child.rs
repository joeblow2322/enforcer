use {
    super::{
        cnst::MEMBER_VAR,
        t::{Finished, Member},
    },
    crate::t::Mode,
    std::{
        env,
        io::{self, IsTerminal},
        process::{Command, Output},
    },
};

pub fn args(rules: &[String], mode: Mode, cached: bool) -> Vec<String> {
    let mut args = rules.to_vec();
    if !cached {
        args.push("--no-cache".to_owned());
    }
    match mode {
        Mode::Check => {}
        Mode::Fix => args.push("--fix".to_owned()),
        Mode::Report => args.push("--report".to_owned()),
    }
    args
}

pub fn wants_colour() -> bool {
    io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none()
}

pub fn run(member: &Member, args: &[String], colour: bool) -> Finished {
    let mut command = Command::new(env::current_exe().unwrap_or_default());
    command
        .current_dir(&member.dir)
        .args(args)
        .env(MEMBER_VAR, "1");
    if colour {
        command.env("CLICOLOR_FORCE", "1");
    }
    match command.output() {
        Ok(output) => _finished(&output),
        Err(e) => Finished {
            code: 2,
            stdout: String::new(),
            stderr: format!(
                "enforcer: could not start a check of {}: {e}\n",
                member.name
            ),
        },
    }
}

// not-obvious: a signal or a panic (101) counts as unusable, like enforcer's own exit 2
fn _finished(output: &Output) -> Finished {
    let code = output.status.code().filter(|code| *code <= 2).unwrap_or(2);
    Finished {
        code,
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}
