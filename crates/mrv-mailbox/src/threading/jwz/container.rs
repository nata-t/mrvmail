use std::collections::HashMap;

/// Index of a container in the arena.
pub type Cid = usize;

/// A slot in the tree: a message we have, or a placeholder for one that
/// others reference.
#[derive(Debug, Clone, Default)]
pub struct Container {
    /// Index into the input messages; `None` for a placeholder.
    pub message: Option<usize>,
    pub parent: Option<Cid>,
    pub children: Vec<Cid>,
}

/// All containers, and the Message-ID table that finds them.
#[derive(Debug, Default)]
pub struct Arena {
    pub containers: Vec<Container>,
    pub by_id: HashMap<String, Cid>,
}

impl Arena {
    /// A new, unlinked container.
    pub fn add(&mut self, message: Option<usize>) -> Cid {
        self.containers.push(Container {
            message,
            ..Container::default()
        });
        self.containers.len() - 1
    }

    /// The container for a Message-ID, made as a placeholder if new.
    pub fn for_id(&mut self, id: &str) -> Cid {
        if let Some(&cid) = self.by_id.get(id) {
            return cid;
        }
        let cid = self.add(None);
        self.by_id.insert(id.to_owned(), cid);
        cid
    }

    /// Whether `ancestor` is `node` or above it.
    pub fn is_ancestor(&self, ancestor: Cid, node: Cid) -> bool {
        let mut current = Some(node);
        while let Some(c) = current {
            if c == ancestor {
                return true;
            }
            current = self.containers[c].parent;
        }
        false
    }

    // ANCHOR: link
    /// Makes `child` a child of `parent`, moving it from any old parent.
    /// Refuses (returns false) when that would make a loop.
    pub fn link(&mut self, parent: Cid, child: Cid) -> bool {
        if self.is_ancestor(child, parent) {
            return false;
        }
        self.unlink(child);
        self.containers[child].parent = Some(parent);
        self.containers[parent].children.push(child);
        true
    }
    // ANCHOR_END: link

    /// Detaches `child` from its parent, if it has one.
    pub fn unlink(&mut self, child: Cid) {
        if let Some(old) = self.containers[child].parent.take() {
            self.containers[old].children.retain(|&c| c != child);
        }
    }

    /// The top of `cid`'s tree.
    pub fn root_of(&self, mut cid: Cid) -> Cid {
        while let Some(parent) = self.containers[cid].parent {
            cid = parent;
        }
        cid
    }

    /// The nearest container above `cid` that holds a message.
    pub fn present_ancestor(&self, cid: Cid) -> Option<usize> {
        let mut current = self.containers[cid].parent;
        while let Some(c) = current {
            if let Some(message) = self.containers[c].message {
                return Some(message);
            }
            current = self.containers[c].parent;
        }
        None
    }
}
