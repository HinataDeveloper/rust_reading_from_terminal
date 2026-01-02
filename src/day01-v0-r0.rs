use std::io::{self, Write};

fn main() {
    let mut input_data = String::new();

    print!("enter some text: ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input_data)
        .expect("error in reading from terminal ...");

    println!("what you typed is: {input_data}");

    println!("\n The End ...\n");
}
