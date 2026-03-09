// ===== RadixTree =====

use std::{mem, ptr};

#[derive(Debug)]
pub struct RadixTree<T> {
    branches: Vec<BranchKind<T>>,
}

impl<T> Default for RadixTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> RadixTree<T> {
    pub fn new() -> Self {
        Self { branches: vec![] }
    }

    pub fn insert(&mut self, key: &[u8], value: T) {
        let mut key_ref = key;
        let mut branches = &mut self.branches;
        'a: loop {
            // cannot use Iterator here, because it will consume `branches`
            let mut i = 0;

            while i < branches.len() {
                let key = branches[i].key();
                let len = match_prefix(key, key_ref);
                if len == 0 {
                    i += 1;
                    continue;
                }
                if key.len() == len && key_ref.len() == len {
                    panic!("duplicate key");
                }

                let branch_mut = &mut branches[i];
                key_ref = &key_ref[len..];
                let branch = branch_mut.make_branch(len);
                branches = &mut branch.branches;

                continue 'a;
            }

            break;
        }

        // nothing matched, push new branch
        branches.push(BranchKind::leaf(key_ref.into(), value));
    }

    pub fn get(&self, key: &[u8]) -> Option<&T> {
        let mut key_ref = key;
        let mut branches = &self.branches;
        'a: loop {
            for branch in branches {
                match branch {
                    BranchKind::Branch(branch) => {
                        if !key_ref.starts_with(&branch.key) {
                            continue;
                        }
                        key_ref = &key_ref[branch.key.len()..];
                        branches = &branch.branches;
                        continue 'a;
                    },
                    BranchKind::Leaf(l) => {
                        if l.key.as_ref() != key_ref {
                            continue;
                        }
                        return Some(&l.value);
                    }
                }
            }
            return None;
        }
    }
}

// ===== Branch =====

type Key = Box<[u8]>;

enum BranchKind<T> {
    Branch(Branch<T>),
    Leaf(Leaf<T>),
}

#[derive(Debug)]
struct Branch<T> {
    key: Key,
    branches: Vec<BranchKind<T>>,
}

#[derive(Debug)]
struct Leaf<T> {
    key: Key,
    value: T,
}

impl<T> BranchKind<T> {
    fn leaf(key: Key, value: T) -> Self {
        Self::Leaf(Leaf { key, value })
    }

    fn key(&self) -> &[u8] {
        match self {
            BranchKind::Branch(b) => &b.key,
            BranchKind::Leaf(l) => &l.key,
        }
    }

    fn make_branch(&mut self, key_len: usize) -> &mut Branch<T> {
        let leaf = match self {
            BranchKind::Branch(b) => {
                if b.key.len() != key_len {
                    let (prefix, suffix) = b.key.split_at(key_len);
                    let new_branch = Branch { key: prefix.into(), branches: vec![] };
                    b.key = suffix.into();
                    let old_branch = mem::replace(b, new_branch);
                    b.branches.push(BranchKind::Branch(old_branch));
                }
                return b
            },
            BranchKind::Leaf(l) => l,
        };
        let prefix = leaf.key[..key_len].into();
        let suffix = leaf.key[key_len..].into();
        let leaf = unsafe { ptr::read(leaf) };
        let branch = Branch {
            key: prefix,
            branches: vec![BranchKind::leaf(suffix, leaf.value)],
        };
        unsafe { ptr::write(self, BranchKind::Branch(branch)) };
        match self {
            BranchKind::Branch(branch) => branch,
            _ => unreachable!(),
        }
    }
}

fn match_prefix(k1: &[u8], k2: &[u8]) -> usize {
    k1.iter().zip(k2).map_while(|(c1, c2)|(c1 == c2).then_some(1)).sum()
}

impl<T: std::fmt::Debug> std::fmt::Debug for BranchKind<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Branch(b) => b.fmt(f),
            Self::Leaf(l) => l.fmt(f),
        }
    }
}

// ===== Tests =====

#[test]
fn test_radix_tree() {
    let mut tree = RadixTree::new();
    let mut expect_map = Vec::<(&'static [u8], _)>::new();

    assert!(tree.get(b"binding").is_none());

    macro_rules! insert {
        ($key:expr, $val:expr) => {
            tree.insert($key, $val);
            expect_map.push(($key, $val));
        };
    }
    macro_rules! assert_tree {
        () => {
            let mut i = 0;
            while i < expect_map.len() {
                let (k, v) = &expect_map[i];
                assert_eq!(tree.get(k), Some(v));
                i += 1;
            }
        }
    }

    insert!(b"binding", 42);
    insert!(b"building", 49);
    assert_tree!();

    insert!(b"tree", 51);
    assert_tree!();

    insert!(b"triple", 53);
    assert_tree!();

    insert!(b"triple attempt", 55);
    assert_tree!();
}

