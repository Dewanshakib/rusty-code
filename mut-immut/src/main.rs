fn main() {
    /* without mut this counter variable cannot be changed
    let counter : i64 = 10;
    counter++;
    */

    // with mut now we can update or re-assign the counter
    let mut counter : i64 = 10;
    counter+=1;
    println!("Value of counter: {}",counter); 
}
