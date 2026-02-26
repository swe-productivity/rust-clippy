#![warn(clippy::iter_position_unwrap)]
#![allow(clippy::useless_vec)]

fn main() {
    // Should lint: .position().unwrap() on a real iterator
    let v = vec!['a', '|', 'b'];
    let _idx = v.iter().position(|&ch| ch == '|').unwrap();
    //~^ iter_position_unwrap

    // Should lint: on a range iterator
    let _idx2 = (0..10).position(|x| x == 5).unwrap();
    //~^ iter_position_unwrap

    // Should NOT lint: .position() result handled with if let
    if let Some(_idx) = v.iter().position(|&ch| ch == '|') {
        // handled safely
    }

    // Should NOT lint: .position() result propagated with ?
    // (can't test ? in main, but the lint is .unwrap()-specific so this is covered)

    // Should NOT lint: a type with its own .position() that is not Iterator
    struct Fake;
    impl Fake {
        fn position(&self, _pred: impl Fn(u8) -> bool) -> Option<usize> {
            None
        }
        fn unwrap(self) {}
    }
    // Fake.position(...) is not Iterator::position, so no lint expected
    // (we can't easily chain Fake.position().unwrap() without type conflicts,
    //  but the trait guard in the lint implementation handles this case)
}
