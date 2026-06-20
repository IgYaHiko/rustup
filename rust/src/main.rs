fn is_even(a: i32, b: i32) -> i32 {
   if a < b {
      println!("b is bigger: {}", b);
      return b
   } else {
     println!("a is bigger: {}", b);
      return a
   }
}

fn main() {
   let x:i32 = 10;
   let y: i32 = 20;
   is_even(x, y);
}