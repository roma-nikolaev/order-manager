use std::collections::HashMap;
use super::node::Node;

#[derive(Debug)]
pub struct Deque<T> {
    data: Vec<Option<Node<T>>>,
    free: Vec<usize>,
    head: Option<usize>,
    tail: Option<usize>,
    len: usize,
    pos: HashMap<u64, usize>,
    next_id: u64,
}

impl<T> Deque<T> {
    pub fn new() -> Self {
        Deque{data:vec![], free: vec![], head: None, tail: None, len: 0 , pos: HashMap::new(), next_id: 0}
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn push_back(&mut self, value: T) -> u64 {
        let id = self.get_id();
        let idx = self.get_free_slot();

        let old_tail = self.tail;
        self.data[idx] = Some(Node {
            id,
            value,
            prev_id: old_tail,
            next_id: None,
        });

        match old_tail {
            None => {
                self.head = Some(idx);
                self.tail = Some(idx);
            }
            Some(t) => {
                self.data[t].as_mut().unwrap().next_id = Some(idx);
                self.tail = Some(idx);
            }
        }

        self.pos.insert(id, idx);
        self.len += 1;

        id
    }

    pub fn push_front(&mut self, value: T) -> u64 {
        let id = self.get_id();
        let idx = self.get_free_slot();

        let old_head = self.head;
        self.data[idx] = Some(Node {
            id,
            value,
            prev_id: None,
            next_id: old_head,
        });

        match old_head {
            None => {
                self.head = Some(idx);
                self.tail = Some(idx);
            }
            Some(t) => {
                self.data[t].as_mut().unwrap().prev_id = Some(idx);
                self.head = Some(idx);
            }
        }

        self.pos.insert(id, idx);
        self.len += 1;

        id
    }

    pub fn peek_front(&self) -> Option<&T> {
        match self.head {
            None => None,
            Some(idx) => {
                self.data[idx].as_ref().map(|item| &item.value)
            }
        }
    }

    pub fn peek_back(&self) -> Option<&T> {
        match self.tail {
            None => None,
            Some(idx) => {
                self.data[idx].as_ref().map(|item| &item.value)
            }
        }
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let idx = self.head?;
        let node = self.data[idx].take()?;
        let next = node.next_id;

        self.head = next;

        self.reassign_next(next, None);

        self.len -= 1;
        self.free.push(idx);
        self.pos.remove(&node.id);

        Some(node.value)
    }

    pub fn pop_back(&mut self) -> Option<T> {
        let idx = self.tail?;
        let node = self.data[idx].take()?;
        let prev = node.prev_id;

        self.tail = prev;

        self.reassign_prev(prev,None);


        self.len -= 1;
        self.free.push(idx);
        self.pos.remove(&node.id);

        Some(node.value)
    }

    pub fn remove(&mut self, id: u64) -> Option<T> {
        let idx = *self.pos.get(&id)?;
        let node = self.data[idx].take()?;

        let prev = node.prev_id;
        let next = node.next_id;
        self.reassign_prev(prev, next);
        self.reassign_next(next, prev);

        self.len -= 1;
        self.free.push(idx);
        self.pos.remove(&id);

        Some(node.value)
    }

    fn reassign_next(&mut self, next: Option<usize>, prev: Option<usize>) {
        match next {
            Some(next_id) => {
                self.data[next_id].as_mut().unwrap().prev_id = prev;
            }
            None => {
                self.tail = prev;
            }
        }
    }

    fn reassign_prev(&mut self, prev: Option<usize>, next: Option<usize>) {
        match prev {
            Some(prev_id) => {
                self.data[prev_id].as_mut().unwrap().next_id = next;
            }
            None => {
                self.head = next;
            }
        }
    }
    fn get_free_slot(&mut self) -> usize {
        match self.free.pop() {
            Some(free) => free,
            None => {
                let idx = self.data.len();
                self.data.push(None);
                idx
            }
        }
    }

    fn get_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}