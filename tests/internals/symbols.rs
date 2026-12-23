use crate::sym::Sym;
use crate::fast_hash::{FxBuildHasher, FxHashMap, FxHasher};
use std::hash::Hasher;

#[test]
fn identifier_symbols_are_interned_and_round_trip() {
    let first = Sym::new("internal_symbol_case");
    let same = Sym::new("internal_symbol_case");
    let other = Sym::new("different_internal_symbol_case");
    assert_eq!(first, same);
    assert_ne!(first, other);
    assert_eq!(first.as_str(), "internal_symbol_case");
}

#[test]
fn fast_hasher_and_hash_map_support_identifier_keys() {
    let mut first = FxHasher::default();
    first.write(b"identifier");
    let mut second = FxHasher::default();
    second.write(b"identifier");
    assert_eq!(first.finish(), second.finish());

    let mut names: FxHashMap<Sym, usize> = FxHashMap::with_hasher(FxBuildHasher::default());
    names.insert(Sym::new("hashed_name"), 12);
    assert_eq!(names.get(&Sym::new("hashed_name")), Some(&12));
}
