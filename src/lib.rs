// ===== RadixTree =====

use std::ptr;

#[derive(Debug)]
pub struct RadixTree {
    nodes: Vec<Node>,
}

impl Default for RadixTree {
    fn default() -> Self {
        Self::new()
    }
}

impl RadixTree {
    pub fn new() -> Self {
        Self { nodes: vec![] }
    }

    pub fn insert(&mut self, key: KeyRef, value: Val) {
        let mut key_ref = key;
        let mut nodes = &mut self.nodes;
        'a: loop {
            // cannot use Iterator here, because it will consume `branches`
            let mut i = 0;

            while i < nodes.len() {
                let key = &nodes[i].key;
                let len = match_prefix(key, key_ref);
                if len == 0 {
                    i += 1;
                    continue;
                }
                if key.len() == len && key_ref.len() == len {
                    panic!("duplicate key");
                }

                let node_mut = &mut nodes[i];
                key_ref = &key_ref[len..];
                nodes = node_mut.make_edges(len);

                continue 'a;
            }

            break;
        }

        // nothing matched, push new branch
        nodes.push(Node { key: key_ref.into(), kind: Kind::Value(value) });
    }

    pub fn get(&self, key: &[u8]) -> Option<&Val> {
        let mut key_ref = key;
        let mut nodes = &self.nodes;
        'a: loop {
            for node in nodes {
                match &node.kind {
                    Kind::Edges(new_nodes) => {
                        if !key_ref.starts_with(&node.key) {
                            continue;
                        }
                        nodes = new_nodes;
                        key_ref = &key_ref[node.key.len()..];
                        continue 'a;
                    },
                    Kind::Value(val) => {
                        if node.key.as_ref() != key_ref {
                            continue;
                        }
                        return Some(val)
                    },
                }
            }
            return None;
        }
    }
}

// ===== Branch =====

type Key = Box<[u8]>;
type KeyRef<'a> = &'a [u8];
type Val = usize;

#[derive(Debug)]
struct Node {
    key: Key,
    kind: Kind,
}

enum Kind {
    Edges(Vec<Node>),
    Value(Val)
}

impl Node {
    fn make_edges(&mut self, key_len: usize) -> &mut Vec<Node> {
        // PERF: sometimes node that holds value contains empty `key`, for usize value, it can be
        // inlined
        let remake = match &self.kind {
            Kind::Edges(_) => self.key.len() != key_len,
            Kind::Value(_) => true,
        };
        if remake {
            let prefix = self.key[..key_len].into();
            let suffix = self.key[key_len..].into();
            self.key = prefix;

            let kind = unsafe { ptr::read(&self.kind) };
            let node = Node {
                key: suffix,
                kind,
            };
            unsafe { ptr::write(&mut self.kind, Kind::Edges(vec![node])) };
        }
        match &mut self.kind {
            Kind::Edges(nodes) => nodes,
            Kind::Value(_) => unsafe { std::hint::unreachable_unchecked() },
        }
    }
}

fn match_prefix(k1: &[u8], k2: &[u8]) -> usize {
    k1.iter().zip(k2).map_while(|(c1, c2)|(c1 == c2).then_some(1)).sum()
}

impl std::fmt::Debug for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Edges(b) => b.fmt(f),
            Self::Value(v) => f.debug_tuple("Value").field(v).finish(),
        }
    }
}

// ===== Tests =====

#[test]
fn test_radix_tree() {
    let mut tree = RadixTree::new();
    let mut expect_map = Vec::<(&'static [u8], _)>::new();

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

    assert!(tree.get(b"binding").is_none());

    insert!(b"binding", 42);
    insert!(b"building", 49);
    assert_tree!();

    insert!(b"tree", 51);
    assert_tree!();

    insert!(b"triple", 53);
    assert_tree!();

    insert!(b"triple attempt", 55);
    assert_tree!();

    insert!(b"grind", 59);
    assert_tree!();
}

#[test]
#[should_panic]
fn test_duplicate_panic() {
    let mut tree = RadixTree::new();
    tree.insert(b"car", 5);
    tree.insert(b"car", 7);
}

