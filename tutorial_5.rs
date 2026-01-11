// infinite loop
//fn main() {
//    loop {
//        println!("Hello world");
//    }
//}

fn main() {
    //let a: i32 = 0;
    let mut a: i32 = 0;
    loop {
        if a == 5 {
            break;
        }
        println!("Hello world");
        a += 1;
    }
}