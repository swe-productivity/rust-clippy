#![warn(clippy::partial_redundant_field_names)]
#![allow(clippy::redundant_field_names, clippy::no_effect, dead_code, unused_variables)]

mod foo {
    pub const BAR: u8 = 0;
}

struct Person {
    gender: u8,
    age: u8,
    name: u8,
    buzz: u64,
    foo: u8,
}

struct AllShorthand {
    x: u8,
    y: u8,
}

fn main() {
    let gender: u8 = 42;
    let age = 0;
    let fizz: u64 = 0;
    let name: u8 = 0;

    // Mixed: some fields are shortenable, some are not.
    // Should trigger partial_redundant_field_names.
    let me = Person {
        gender: gender,
        //~^ partial_redundant_field_names
        age: age,
        //~^ partial_redundant_field_names
        name,          // already shorthand, neutral
        buzz: fizz,    // non-shortenable
        foo: foo::BAR, // non-shortenable
    };

    // Mixed with already-shorthand fields.
    let me2 = Person {
        gender,        // already shorthand
        age: age,      // eligible -> partial
        //~^ partial_redundant_field_names
        name: name,    // eligible -> partial
        //~^ partial_redundant_field_names
        buzz: fizz,    // non-shortenable
        foo: foo::BAR, // non-shortenable
    };

    // All fields are shortenable -> REDUNDANT_FIELD_NAMES, not PARTIAL.
    // Should NOT trigger partial_redundant_field_names.
    let x = 1u8;
    let y = 2u8;
    let _ = AllShorthand { x: x, y: y };
}
