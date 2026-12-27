pub fn test_match_int() {
    let myage: u16 = 35;

    match myage {
        35 => {
            println!("My age {}", myage)
        }
        _ => {
            println!("no match");
        }
    }
}
