use {
    super::{child, members, pool, print},
    crate::t::Mode,
};

pub fn run(packages: &[String], rules: &[String], mode: Mode, cached: bool) -> i32 {
    let members = match members::selected(packages) {
        Ok(members) => members,
        Err(message) => {
            eprintln!("enforcer: {message}");
            return 2;
        }
    };
    let args = child::args(rules, mode, cached);
    let colour = child::wants_colour();
    let mut failed = Vec::new();
    let mut code = 0;
    pool::in_order(
        &members,
        |member| child::run(member, &args, colour),
        |member, finished| {
            print::finished(member, &finished);
            if finished.code != 0 {
                failed.push(member.name.as_str());
            }
            code = code.max(finished.code);
        },
    );
    print::summary(&failed, members.len());
    code
}
