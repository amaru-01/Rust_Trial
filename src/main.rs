mod gane {
    pub struct Player {
        pub name: String,
        pub score: i32,
    }

    impl Player {
        pub fn new(name: &str) -> Player {
            Player { name: String::from(name), score: 0 }
        }
    }
}

fn main() {
    let mut player = game::Player::new("Jenny");
    player.score += 10;
    println!("{} has {} points", player.name, player.score);
}