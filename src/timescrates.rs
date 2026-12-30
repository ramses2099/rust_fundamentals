use std::{ops::Sub, time::{Duration, Instant}};

pub fn test_times_crate() -> () {

     let dur1 = Duration::from_secs(15);
     println!("{}", dur1.as_millis());
     let dur2 = Duration::from_millis(5500);

     let dur3 = dur1.sub(dur2);
     println!("{}", dur3.as_millis());
     
     let now = Instant::now();

     std::thread::sleep(Duration::from_millis(200));

     println!("Elapsed {}", now.elapsed().as_millis());
}
