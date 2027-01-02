// use crate::closures::test_closure;

// pub mod closures;
// pub mod iters;
// pub mod matchexp;
// pub mod structs;
// pub mod traits;
// pub mod timescrates;
// pub mod threadsstd;
// pub mod scopethreads;
// pub mod mymutex;
pub mod errorhandler;

fn main() {
    //closures::test_closure();
    //matchexp::test_match_int();
    // structs::test_create_person();
    // traits::test_traits();
    // iters::iter_test();
    // timescrates::test_times_crate();
    // threadsstd::test_treadstd();
    // threadsstd::spawn_thread();
    // scopethreads::test_scope_thread();
    // mymutex::test_mutex();
    
    // thiserror
    // match errorhandler::run(String::from("")) {
    //     Ok(_) => {
    //         println!("Success")
    //     }
    //     Err(e) if e.is_recoverable() => {
    //         println!("Got a recoverable error, please try later")
    //     }
    //     Err(e) => {
    //         eprintln!("Failed... {}", e)
    //     }
    // }
    //anyhow
    errorhandler::from_file("/path/a").unwrap();

}
