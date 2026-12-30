use std::thread::spawn;

pub fn test_treadstd() -> () {
    let mut x: u128 = 0u128;
    for i in 1..500_000 {
        x += i;
    }
    println!("{}", x);
}

pub fn spawn_thread() -> () {
    // clouse
    let thread_fn = || {
        let mut x: u128 = 0u128;
        for i in 1..500_000 {
            x += i;
        }
        println!("The value of x is {}", x);
    };
    println!("Strting new worker thread ....");
    let handle = spawn(thread_fn);
    println!("End new worker thread ....");
    handle.join();
}
