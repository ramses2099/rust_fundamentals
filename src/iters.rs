pub fn iter_test() {
    let mut _names = vec![
        "Emera,Atcock",
        "Eleanora,Barniss",
        "Addison,Andryushchenko",
        "Eric,Frome",
        "Fitz,Sollom",
    ];

    let names_iter = _names.iter();

    for name in names_iter {
        println!("Name: {}", name);
    }
}
