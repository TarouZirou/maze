use rand::seq::SliceRandom;

type MazeMap = Vec<Vec<MapTiles>>;

pub struct Maze {
	pub width: usize,
	pub height: usize,
	pub player: (usize, usize),
	maps: MazeMap,
}

impl Maze {
	pub fn new(width: usize, height: usize) -> Maze {
		let width: usize = match width {
			0 => 1,
			x if x % 2 == 0 => x + 1,
			x => x,
		};
		let height: usize = match height {
			0 => 1,
			y if y % 2 == 0 => y + 1,
			y => y,
		};
		let maps = vec![vec![MapTiles::Wall; width]; height];
		let player = (1, 1);

		Maze {
			width,
			height,
			player,
			maps,
		}
	}

	pub fn init(mut self) -> Self {
		self.maps = create_maze(self.width, self.height);
		self
	}

	fn screen(&self) -> MazeMap {
		let mut maze = self.maps.clone();
		//maze[y][x]である
		maze[self.player.1][self.player.0] = MapTiles::Player;
		maze
	}

	//Aキーが押されていた場合、左に移動する
	pub fn move_left(&mut self) {
		if self.player.0 == 0 {
			return;
		}
		if self.maps[self.player.1][self.player.0 - 1] == MapTiles::Wall {
			return;
		}
		self.player.0 -= 1;
	}

	pub fn move_right(&mut self) {
		if self.player.0 == (self.width - 1) {
			return;
		}
		if self.maps[self.player.1][self.player.0 + 1] == MapTiles::Wall {
			return;
		}
		self.player.0 += 1;
	}

	pub fn move_up(&mut self) {
		if self.player.1 == 0 {
			return;
		}
		if self.maps[self.player.1 - 1][self.player.0] == MapTiles::Wall {
			return;
		}
		self.player.1 -= 1;
	}

	pub fn move_down(&mut self) {
		if self.player.1 == (self.height - 1) {
			return;
		}
		if self.maps[self.player.1 + 1][self.player.0] == MapTiles::Wall {
			return;
		}
		self.player.1 += 1;
	}

	pub fn is_goal(&self) -> bool {
		self.player == (self.width - 2, self.height - 2)
	}
}

#[derive(Copy, Clone, PartialEq)]
enum MapTiles {
	Player,
	Start,
	Goal,
	Wall,
	Path,
}

// 通路が通路に囲まれているか？
fn is_surround_path(maze: &MazeMap, pos: (usize, usize)) -> bool {
	if pos.0 >= maze.len() || pos.1 >= maze[0].len() {
		return false;
	}

	let up: (isize, isize) = (pos.0 as isize, (pos.1 as isize) - 2);
	let down: (isize, isize) = (pos.0 as isize, (pos.1 as isize) + 2);
	let left: (isize, isize) = ((pos.0 as isize) - 2, pos.1 as isize);
	let right: (isize, isize) = ((pos.0 as isize) + 2, pos.1 as isize);

	let up: bool = if up.1 < 0 {
		true
	} else if maze[up.0 as usize][up.1 as usize] == MapTiles::Path {
		true
	} else {
		false
	};

	let down: bool = if down.1 >= maze[0].len() as isize {
		true
	} else if maze[down.0 as usize][down.1 as usize] == MapTiles::Path {
		true
	} else {
		false
	};

	let left: bool = if left.0 < 0 {
		true
	} else if maze[left.0 as usize][left.1 as usize] == MapTiles::Path {
		true
	} else {
		false
	};

	let right: bool = if right.0 >= maze.len() as isize {
		true
	} else if maze[right.0 as usize][right.1 as usize] == MapTiles::Path {
		true
	} else {
		false
	};

	up && down && left && right
}

// 通路の周りに空きがあるものだけを選ぶ
fn determine_path(maze: &MazeMap) -> Vec<(usize, usize)> {
	let mut path: Vec<(usize, usize)> = vec![];
	for i in 0..maze.len() {
		for j in 0..maze[0].len() {
			if i % 2 == 0 || j % 2 == 0 {
				continue;
			}
			if maze[i][j] == MapTiles::Path && !is_surround_path(maze, (i, j)) {
				path.push((i, j));
			}
		}
	}
	path
}

// 穴掘り法で迷路を生成する
// width と height は奇数である必要がある
fn create_maze(width: usize, height: usize) -> MazeMap {
	let start: (usize, usize) = (1, 1);
	let mut maze: MazeMap = vec![vec![MapTiles::Wall; width]; height];
	let mut rng = rand::rng();

	//[下、上、右、左]
	let mut direction_array: Vec<(isize, isize)> = vec![(0, 2), (0, -2), (2, 0), (-2, 0)];

	maze[start.0][start.1] = MapTiles::Path;

	let mut pos: (usize, usize) = start;
	let mut next: (isize, isize);

	loop {
		direction_array.shuffle(&mut rng);
		if direction_array.is_empty() {
			let mut path = determine_path(&maze);
			if path.is_empty() {
				break;
			}
			path.shuffle(&mut rng);
			pos = path[0];

			direction_array = vec![(0, 2), (0, -2), (2, 0), (-2, 0)];
			continue;
		}

		let direction: (isize, isize) = direction_array[0];
		next = (pos.0 as isize + direction.0, pos.1 as isize + direction.1);

		//nextがmazeの範囲外にある場合
		//ここでnextがusizeとして扱えるかどうか判定する
		//あるいは、もし進んだ先にすでに通路があった場合、進めないようにして、戻る
		if next.0 < 0
			|| next.0 >= height as isize
			|| next.1 < 0
			|| next.1 >= width as isize
			|| maze[next.0 as usize][next.1 as usize] == MapTiles::Path
		{
			direction_array.remove(0);
			continue;
		}

		pos = (next.0 as usize, next.1 as usize);
		maze[next.0 as usize][next.1 as usize] = MapTiles::Path;
		match direction {
			(0, 2) => maze[next.0 as usize][(next.1 - 1) as usize] = MapTiles::Path,
			(0, -2) => maze[next.0 as usize][(next.1 + 1) as usize] = MapTiles::Path,
			(2, 0) => maze[(next.0 - 1) as usize][next.1 as usize] = MapTiles::Path,
			(-2, 0) => maze[(next.0 + 1) as usize][next.1 as usize] = MapTiles::Path,
			_ => {}
		}

		direction_array = vec![(0, 2), (0, -2), (2, 0), (-2, 0)];
	}
	maze[start.0][start.1] = MapTiles::Start;
	maze[height - 2][width - 2] = MapTiles::Goal;

	maze
}

// 迷路の描画
impl std::fmt::Display for Maze {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for line in self.screen().iter() {
			for &map in line {
				let symbol = match map {
					MapTiles::Start => "S",
					MapTiles::Goal => "G",
					MapTiles::Wall => "█",
					MapTiles::Path => " ",
					MapTiles::Player => "*",
				};
				write!(f, "{}", symbol)?;
			}
			write!(f, "\n")?;
		}
		Ok(())
	}
}

#[test]
fn test_create_maze() {
	let maze = Maze::new(21, 21).init();
	println!("{}", maze);
}
