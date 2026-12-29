pub fn iter_test() {
    let mut _names = vec![
        "Emera,Atcock",
        "Eleanora,Barniss",
        "Addison,Andryushchenko",
        "Eric,Frome",
        "Fitz,Sollom",
    ];

    let mut _names2 = vec![
        "Tasha,Armatys",
        "Willette,Curr",
        "Neal,Schleicher",
        "Giraldo,",
    ];

    // let names_iter1 = _names.iter();
    // let names_iter2 = _names2.iter();

    // let names_iter3 = _names.iter().chain(_names2.iter());

    // for name in names_iter3 {
    //     println!("Name: {}", name);
    // }

    // names_iter1.next();

    // let item01 = names_iter1.next();
    // println!("First Element In names: {}", item01.unwrap());

    _names.append(&mut _names2);

    // map function
    let _names_itr_string = _names.iter().map(|e| String::from(*e));
    let _new_names_itr_string = _names_itr_string.map(|mut n| {
        n.push_str(" <-full name");
        return n;
    });

    _new_names_itr_string
        .clone()
        .for_each(|e| println!("{}", e));
    // print last element
    println!("================Last element==================================");
    println!("{}", _new_names_itr_string.clone().last().unwrap());
    // step_by
    println!("================Step by element==================================");
    let mut stepby = _new_names_itr_string.clone().step_by(2);
    println!("Step: {}", stepby.next().unwrap());
    println!("Step: {}", stepby.next().unwrap());
    println!("Step: {}", stepby.next().unwrap());
    


}
