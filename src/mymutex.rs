use std::thread::scope;
use std::{ops::AddAssign, sync::Mutex};

pub fn test_mutex() -> () {
    let score = Mutex::new(0u16);

    // let unlock_data = score.lock();

    // let mut data = unlock_data.unwrap();
    // data.add_assign(5);

    // println!("{:?}", data);

    let myfunc = || {
        println!("Thread 1 is waitting for mutex lock ...");
        let mut data = score.lock().unwrap();
        for i in 1..10 {
            data.add_assign(i);
            println!("Thread 1 i value {}", i);
        }
    };

    let myfunc2 = || {
        println!("Thread 2 is waitting for mutex lock ...");
        let mut data = score.lock().unwrap();
        for i in 1..10 {
            data.add_assign(i);
            println!("Thread 2 i value {}", i);
        }
    };

    _ = scope(|scope| {
        scope.spawn(myfunc);
    });

    _ = scope(|scope| {
        scope.spawn(myfunc2);
    });

    println!("{:?}", score.lock().unwrap());
}
