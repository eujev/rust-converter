use std::io;

fn main() {
    println!("Tell me the temperature in °C:");

    let mut temp_celcius = String::new();

    io::stdin().read_line(&mut temp_celcius).expect("Failed to read line");

    let temp_celcius: f64 = temp_celcius.trim().parse().expect("Please type a number");
    let temp_fahrenheit = temp_celcius * 1.8 + 32.0;
    println!("THe temperature {temp_celcius}°C is {temp_fahrenheit} °Fahrenheit");
}
