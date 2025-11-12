use core::even;

fn main() {    
    // Test the generated even function
    println!("Testing generated even function:");
    for i in 0..=12 {
        if i <= 10 {
            println!("{} is even: {}", i, even(i));
        } else {
            // This should panic for numbers > 10
            println!("Testing {} (should panic):", i);
            match std::panic::catch_unwind(|| even(i)) {
                Ok(result) => println!("{} is even: {}", i, result),
                Err(_) => println!("{} caused a panic as expected (out of range)", i),
            }
        }
    }

    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
