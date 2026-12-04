use std::mem;

pub fn take(args: &mut Vec<String>) -> Result<(Vec<String>, bool), String> {
    let (mut packages, mut whole, mut rest) = (Vec::new(), false, Vec::new());
    let mut remaining = mem::take(args).into_iter();
    while let Some(arg) = remaining.next() {
        match arg.as_str() {
            "--workspace" => whole = true,
            "-p" | "--package" => packages.push(
                remaining
                    .next()
                    .ok_or(format!("{arg} needs a crate name"))?,
            ),
            _ => match arg.strip_prefix("--package=") {
                Some(name) => packages.push(name.to_owned()),
                None => rest.push(arg),
            },
        }
    }
    *args = rest;
    Ok((packages, whole))
}
