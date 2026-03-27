#![warn(clippy::manual_get_disjoint)]

fn linted_with_nth() {
    let arr = [1, 2, 3, 4, 5];
    let mut iter = arr.iter();
    iter.nth(0);
    let item1 = iter.nth(1);
    let item2 = iter.nth(2);
    let item3 = iter.nth(3);
    let _ = (item1, item2, item3);
}


fn linted_without_nth() {
    let arr = [1, 2, 3, 4, 5];
    let mut iter = arr.iter();
    iter.next();
    let item1 = iter.next().unwrap();

    let item2 = iter.next().unwrap();

    let item3 = iter.next().unwrap();
    let _ = (item1, item2, item3);
}

#[clippy::msrv = "1.94.0"]
fn msrv_1_94() {
    let arr = [1, 2, 3, 4, 5];
    let mut iter = arr.iter();
    iter.nth(0);
    let item1 = iter.nth(1);
    let item2 = iter.nth(2);
    let item3 = iter.nth(3);
    let _ = (item1, item2, item3);
}
