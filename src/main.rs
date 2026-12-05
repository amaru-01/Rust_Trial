/* Inside main(), complete the following steps:
Create a variable named first_name with the value "John"
Create a mutable variable named age with the value 30
Change the value of age to 31
Use println!() with two {} to print John is 31 years old. */

fn main() {
    // Create a variable named first_name with the value "John"
    let first_name = "John";
    
    // Create a mutable variable named age with the value 30
    let mut age = 30;
    
    // Change the value of age to 31
    age = 31;
    
    // Use println!() with two {} to print John is 31 years old.
    println!("{} is {} years old.", first_name, age);
}