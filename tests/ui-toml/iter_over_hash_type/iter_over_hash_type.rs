#![warn(clippy::iter_over_hash_type)]
use std::collections::HashMap;


struct MyUnordered(Vec<i32>);
struct MyReasoned(Vec<i32>);

impl IntoIterator for MyUnordered {
    type Item = i32;
    type IntoIter = std::vec::IntoIter<i32>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a MyReasoned {
    type Item = &'a i32;
    type IntoIter = std::vec::IntoIter<&'a i32>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

fn main() {
    let my_unordered = MyUnordered(vec![1, 2, 3]);
    let my_reasoned = MyReasoned(vec![4, 5, 6]);

    for x in my_unordered {
        let _ = x;
    }

    for x in &my_reasoned {
        let _ = x;
    }

    let map = HashMap::<i32, i32>::new();
    for (k, v) in map {
        let _ = (k, v); 
    }
}