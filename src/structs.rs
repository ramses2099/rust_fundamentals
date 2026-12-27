#[allow(dead_code)]
struct Vehicle {
    manufacturer: String,
    model: String,
    year: u16,
    color: String,
}

fn new_vehicle() -> Vehicle {
    let v1 = Vehicle {
        manufacturer: "ford".to_string(),
        model: "Mustan".to_string(),
        year: 1995,
        color: "red".to_string(),
    };
    return v1;
}

#[allow(dead_code)]
struct Person {
    first_name: String,
    last_name: String,
    birth_year: u16,
    birth_month: u8,
}

fn new_person() -> Person {
    let p1: Person = Person {
        first_name: "jaun".to_string(),
        last_name: "perez".to_string(),
        birth_year: 1990,
        birth_month: 7,
    };
    return p1;
}

pub fn test_create_person() {
    let p1 = new_person();
    println!("first_name: {0}", p1.first_name);
    println!("last_name: {0}", p1.last_name);
    println!("birth_year: {0}", p1.birth_year);
    println!("birth_month: {0}", p1.birth_month);

    let v1 = new_vehicle();
    println!("manufacturer: {0}", v1.manufacturer);
    println!("model: {0}", v1.model);
    println!("year: {0}", v1.year);
    println!("color: {0}", v1.color);
}
