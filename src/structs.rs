use std::cell::Cell;

#[allow(dead_code)]
#[derive(Debug)]
struct VehicleTuple(String, String, u16, VehicleColor);

fn new_vehicletuple() -> VehicleTuple {
    let v1 = VehicleTuple(
        "Hyunday".to_string(),
        "Elantra".to_string(),
        1995,
        VehicleColor::Black,
    );
    return v1;
}

#[allow(dead_code)]
#[derive(Debug)]
enum VehicleColor {
    Red,
    Blue,
    Black,
    Green,
    White,
}

#[allow(dead_code)]
#[derive(Debug)]
struct Vehicle {
    manufacturer: String,
    model: String,
    year: u16,
    color: VehicleColor,
}

impl Vehicle {
    // Instance method
    fn paint(&mut self, color: VehicleColor) {
        self.color = color;
    }

    // Static method
    fn create_vehicle() -> Vehicle {
        let v1 = Vehicle {
            manufacturer:"Default".to_string(),
            model: "Default".to_string(),
            year: 1995,
            color: VehicleColor::Black,
        };
        return v1;
    }
}

fn new_vehicle() -> Vehicle {
    let v1 = Vehicle {
        manufacturer: "Ford".to_string(),
        model: "Mustan".to_string(),
        year: 1995,
        color: VehicleColor::Red,
    };
    return v1;
}

#[allow(dead_code)]
struct Person {
    first_name: Cell<String>,
    last_name: String,
    birth_year: u16,
    birth_month: u8,
}

fn new_person() -> Person {
    let p1: Person = Person {
        first_name: Cell::from("jaun".to_string()),
        last_name: "perez".to_string(),
        birth_year: 1990,
        birth_month: 7,
    };
    return p1;
}

pub fn test_create_person() {
    let p1 = new_person();
    println!("first_name: {0}", p1.first_name.take().to_string());
    println!("last_name: {0}", p1.last_name);
    println!("birth_year: {0}", p1.birth_year);
    println!("birth_month: {0}", p1.birth_month);

    let mut v1 = Vehicle::create_vehicle();
    println!("{:?}", v1);

    v1.paint(VehicleColor::Blue);
    println!("{:?}", v1);

    let vt1 = new_vehicletuple();
    println!("{:?}", vt1);

}
