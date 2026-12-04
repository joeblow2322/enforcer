use {
    super::t::Member,
    crate::{c::cargo, t::Package},
    std::path::Path,
};

pub fn selected(packages: &[String]) -> Result<Vec<Member>, String> {
    let metadata = cargo::metadata()?;
    let mut members: Vec<Member> = metadata
        .packages
        .into_iter()
        .filter(|package| metadata.workspace_members.contains(&package.id))
        .map(_member)
        .collect();
    members.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(unknown) = packages.iter().find(|name| !_has(&members, name)) {
        return Err(_unknown(unknown, &members));
    }
    if !packages.is_empty() {
        members.retain(|member| packages.contains(&member.name));
    }
    Ok(members)
}

fn _member(package: Package) -> Member {
    let dir = package.manifest_path.parent().map(Path::to_path_buf);
    Member {
        name: package.name,
        dir: dir.unwrap_or_default(),
    }
}

fn _has(members: &[Member], name: &str) -> bool {
    members.iter().any(|member| member.name == name)
}

fn _unknown(name: &str, members: &[Member]) -> String {
    let names: Vec<&str> = members.iter().map(|member| member.name.as_str()).collect();
    format!(
        "no workspace member named '{name}'\nworkspace members: {}",
        names.join(", ")
    )
}
