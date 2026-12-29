struct Person<T>
where
    T: Animal,
{
    name: String,
    pet: T,
}

trait Animal {
    fn make_sound(&self);
}

struct Dog {}
impl Animal for Dog {
    fn make_sound(&self) {
        println!("Barking...");
    }
}

#[allow(dead_code)]
struct Cat {}
impl Animal for Cat {
    fn make_sound(&self) {
        println!("Mewo Mewo...");
    }
}

#[allow(dead_code)]
struct Bear {}
impl Animal for Bear {
    fn make_sound(&self) {
        println!("Roar Roar...");
    }
}

#[allow(dead_code)]
struct Tiger {}
impl Animal for Tiger {
    fn make_sound(&self) {
        println!("Roar Roar...");
    }
}

pub fn test_traits() {
    // TODO: here ...
    let p1 = Person {
        name: String::from("Jaun"),
        pet: Cat {},
    };
    p1.pet.make_sound();
}
