use {
    super::{
        holes, id,
        t::{Candidate, Config, Group},
    },
    std::collections::HashMap,
    syn::Block,
};

pub fn merge(candidates: Vec<Candidate>, config: &Config) -> Vec<Group> {
    let mut groups = Vec::new();
    for bucket in _partition(candidates, |c| &c.shape.block) {
        if bucket.len() >= 2 {
            groups.extend(_bucket_groups(bucket, config));
        }
    }
    groups
}

// not-obvious: keyed by hash, as cloning deep blocks into a map is slow; the full
// compare within a hash keeps a collision from joining two different blocks
fn _partition(
    candidates: Vec<Candidate>,
    key: fn(&Candidate) -> &Block,
) -> Vec<Vec<Candidate>> {
    let mut by_hash: HashMap<u64, Vec<usize>> =
        HashMap::with_capacity(candidates.len());
    let mut parts: Vec<Vec<Candidate>> = Vec::new();
    for candidate in candidates {
        let same_hash = by_hash.entry(id::hash(key(&candidate))).or_default();
        match same_hash
            .iter()
            .find(|&&i| key(&parts[i][0]) == key(&candidate))
        {
            Some(&i) => parts[i].push(candidate),
            None => {
                same_hash.push(parts.len());
                parts.push(vec![candidate]);
            }
        }
    }
    parts
}

// not-obvious: a skeleton bucket holds every fragment of that shape, related or
// not, so it is first split into exactly-equal clusters and those are only
// merged back together while the merged form stays within the hole budget
fn _bucket_groups(bucket: Vec<Candidate>, config: &Config) -> Vec<Group> {
    let mut clusters = _partition(bucket, |c| &c.canonical);
    clusters.sort_by_cached_key(|cluster| _id(cluster));
    _merged(clusters, config)
        .into_iter()
        .filter_map(|cluster| _group(cluster, config))
        .collect()
}

fn _merged(clusters: Vec<Vec<Candidate>>, config: &Config) -> Vec<Vec<Candidate>> {
    let mut out: Vec<Vec<Candidate>> = Vec::new();
    for cluster in clusters {
        match out.iter_mut().find(|acc| _fits(acc, &cluster, config)) {
            Some(acc) => acc.extend(cluster),
            None => out.push(cluster),
        }
    }
    out
}

fn _fits(acc: &[Candidate], cluster: &[Candidate], config: &Config) -> bool {
    let joined: Vec<&Candidate> = acc.iter().chain(cluster.iter()).collect();
    holes::of(&joined).len() <= config.max_holes
}

fn _group(cluster: Vec<Candidate>, config: &Config) -> Option<Group> {
    if cluster.len() < 2 {
        return None;
    }
    let found = holes::of(&cluster.iter().collect::<Vec<_>>());
    if found.len() * config.min_nodes_per_hole > cluster[0].shape.nodes {
        return None;
    }
    let id = _id(&cluster);
    let occurrences = cluster.into_iter().map(|c| c.occurrence).collect();
    Some(Group {
        id,
        holes: found,
        occurrences,
    })
}

// not-obvious: the smallest member digest keeps the id stable no matter what
// order the files were walked in, and keeps hole-free groups on the id they had
// before holes existed
fn _id(cluster: &[Candidate]) -> String {
    cluster
        .iter()
        .map(|c| id::digest(&c.canonical))
        .min()
        .unwrap_or_default()
}
