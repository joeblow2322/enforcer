use {
    super::t::{Finished, Member},
    colored::Colorize,
    std::io::{self, Write},
};

pub fn finished(member: &Member, finished: &Finished) {
    let mut lines = finished.stdout.lines();
    if let (Some(line), None, 0, true) = (
        lines.next(),
        lines.next(),
        finished.code,
        finished.stderr.is_empty(),
    ) {
        println!("{} {line}", format!("{}:", member.name).bold());
        return;
    }
    println!("{}", format!("{}:", member.name).bold());
    print!("{}", finished.stdout);
    let _ = io::stdout().flush();
    eprint!("{}", finished.stderr);
}

pub fn summary(failed: &[&str], total: usize) {
    if failed.is_empty() {
        println!(
            "{} {total} {} passed",
            "[Success]".green().bold(),
            _crates(total)
        );
        return;
    }
    println!(
        "{} {} of {total} {} failed: {}",
        "[Failed]".red().bold(),
        failed.len(),
        _crates(total),
        failed.join(", ")
    );
}

fn _crates(count: usize) -> &'static str {
    if count == 1 { "crate" } else { "crates" }
}
