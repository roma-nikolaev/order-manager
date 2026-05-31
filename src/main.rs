use hft::dequeue::Deque;

fn main() {
    let mut deque = Deque::new();

    deque.push_back( 1);
    deque.push_back(2);
    deque.push_back(3);

    println!("{:?}", deque);
    println!("{:?}", deque.remove(0));
    println!("{:?}", deque.remove(1));
    println!("{:?}", deque.remove(2));
    println!("{:?}", deque.remove(3));
    println!("{:?}", deque);


    deque.push_back( 1);
    deque.push_back(2);
    deque.push_back(3);
    println!("{:?}", deque);
    
}
