//Split by string

fn main() {
    let fruits = "apple,banana,cherry";
    for fruit in fruits.split(",") {
        println!("{}", fruit);
    }
}