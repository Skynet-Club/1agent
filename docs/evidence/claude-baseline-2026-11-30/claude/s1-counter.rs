pub fn sum_to(n: u32) -> u32 {
    (1..=n).sum()
}
fn main() {
    assert_eq!(sum_to(5), 15);
    println!("ok");
}
