
#[derive(Debug)]
pub struct Node<T> {
    pub id: u64,
    pub value: T,
    pub prev_id: Option<usize>,
    pub next_id: Option<usize>,
}