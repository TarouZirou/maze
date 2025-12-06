mod maze;
use maze::Maze;

fn main() {
	let mut maze = Maze::new(21, 21).init();
	println!("{}", maze);
}
