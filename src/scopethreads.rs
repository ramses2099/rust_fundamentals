use std::thread::{Scope, scope};

struct Person {
    first_name: String,
}

pub fn test_scope_thread() -> () {
    let age = 45;
    let person01 = Person {
        first_name: String::from("pepe"),
    };

    let print_age = || {
        println!("Your age is {age}");
        println!("Person first_name: {}", &person01.first_name);
    };

    // let _result = spawn(print_age).join();
    scope(|scope: &Scope<'_, '_>| {
        scope.spawn(print_age);
    });

    println!("Your age is {age}");
    println!("Person first_name: {}", person01.first_name);
    println!("Finishe printing age");
}
