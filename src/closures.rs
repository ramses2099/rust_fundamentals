// closure tutorial
pub fn test_closure() {
    let add = |x, y| -> i32 { x + y };
    let rs = add(10, 20);
    println!("result {}", rs);
}
