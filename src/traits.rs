struct Person<T>
where
    T: Animal,
{
    pet: T,
}

trait Animal {}

struct Dog {}

impl Dog {
    fn bark(&self) {
        println!("Bark!");
    }
}

impl Animal for Dog {}

#[allow(dead_code)]
struct Cat {}

impl Animal for Cat {}

#[allow(dead_code)]
struct Bear {}

impl Animal for Bear {}

#[allow(dead_code)]
struct Tiger {}

impl Animal for Tiger {}

pub fn test_traits() {
    // TODO: here ...
    let p1 = Person { pet: Dog {} };
}
