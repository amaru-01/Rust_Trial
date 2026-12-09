fn main() {
   let mut num = 1;

   while num <= 10 {
    if num % 2 == 0 {
        println!("{} is even", num);
    } else {
        println!("{} is odd", num);
    }
   }
}