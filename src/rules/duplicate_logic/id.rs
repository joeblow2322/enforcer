use {
    std::{
        collections::hash_map::DefaultHasher,
        hash::{Hash, Hasher},
    },
    syn::Block,
};

// not-obvious: `DefaultHasher` has fixed keys, so its output is stable across
// runs (unlike `RandomState`), which is required for a copy-pasteable ignore id
pub fn digest(canonical: &Block) -> String {
    format!("{:08x}", (hash(canonical) & 0xffff_ffff) as u32)
}

pub fn hash(block: &Block) -> u64 {
    let mut hasher = DefaultHasher::new();
    block.hash(&mut hasher);
    hasher.finish()
}
