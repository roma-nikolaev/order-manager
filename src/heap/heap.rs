use std::collections::HashMap;
use crate::heap::node::Node;
use super::types::HeapType;

#[derive(Debug)]
pub struct Heap<T: Ord> {
    data: Vec<Node<T>>,
    pos: HashMap<u64, usize>,
    heap_type: HeapType,
    next_id: u64,
}

impl<T: Ord> Heap<T> {
    pub fn new(heap_type: HeapType) -> Self {
        Self {data: vec![], heap_type, pos: HashMap::new(), next_id: 0}
    }

    pub fn from_values(data: Vec<T>, heap_type: HeapType) -> Self {
        let heap_data: Vec<Node<T>> = data
            .into_iter()
            .enumerate()
            .map(|(id, value)| Node { id: id as u64, value })
            .collect();

        let mut pos = HashMap::with_capacity(heap_data.len());
        for (i, node) in heap_data.iter().enumerate() {
            pos.insert(node.id, i);
        }

        let mut heap = Heap {next_id: heap_data.len() as u64, data: heap_data, pos, heap_type };

        for i in (0..heap.data.len() / 2).rev() {
            heap.heapify(i);
        }

        heap
    }

    pub fn push(&mut self, value: T) -> u64 {
        let id = self.get_id();
        self.data.push(Node{id: id, value});

        let mut index = self.size() - 1;
        while index != 0 {
            let p = parent(index);

            match self.heap_type {
                HeapType::Max => {
                    if self.data[p].value >= self.data[index].value {
                        break;
                    }
                }
                HeapType::Min => {
                    if self.data[p].value <= self.data[index].value {
                        break;
                    }
                }
            }

            self.swap_and_update(index, p);
            index = p;
        }

        id
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.data.is_empty() {
             return None
        };

        if self.size() == 1 {
            return self.data.pop().map(|node| node.value);
        };

        let last_index = self.size() - 1;
        self.swap_and_update(0, last_index);
        let item = self.data.pop()?;
        self.heapify( 0);

        Some(item.value)
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.get(0).map(|node| &node.value)
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn heap_type(&self) -> HeapType {
        self.heap_type
    }

    fn remove_(&mut self, index: usize) -> Option<T> {
        let last_index = self.data.len() - 1;
        self.swap_and_update(index, last_index);
        let node = self.data.pop()?;
        self.pos.remove(&node.id);

        if index < self.data.len() {
            self.heapify(index);
        }

        Some(node.value)
    }

    pub fn remove(&mut self, id: u64) -> Option<T> {
        let index = *self.pos.get(&id)?;

        if index >= self.data.len() {
            return None;
        }

        self.remove_(index)
    }

    fn heapify(&mut self, index: usize) {
        let left = left(index);
        let right = right(index);
        let mut best = index;

        best = self.get_best(left, best);
        best = self.get_best(right, best);

        if best != index {
            self.swap_and_update(best, index);
            self.heapify(best);
        }
    }

    fn get_best(&self, index: usize, best: usize) -> usize {
        let mut best = best;
        if index < self.data.len() {
            match self.heap_type {
                HeapType::Min => if self.data[index] < self.data[best] {
                    best = index;
                }
                HeapType::Max => if self.data[index] > self.data[best] {
                    best = index;
                }
            }
        }

        best
    }

    fn swap_and_update(&mut self, i: usize, j: usize) {
        self.data.swap(i, j);

        let id_i = self.data[i].id;
        let id_j = self.data[j].id;

        self.pos.insert(id_i, i);
        self.pos.insert(id_j, j);
    }

    fn get_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

fn parent(index: usize) -> usize {
    (index - 1) / 2
}

fn left(index: usize) -> usize {
    2 * index + 1
}

fn right(index: usize) -> usize {
    2 * index + 2
}