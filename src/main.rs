mod maze;
use maze::Maze;

use getch_rs::{Getch, Key};
use std::sync::{Arc, Mutex};
use std::{thread, time::Duration};

fn main() {
	// 迷路の生成
	let maze = Arc::new(Mutex::new(Maze::new(21, 21).init()));

	// 画面をクリアし、
	//カーソルを一番左上へ移動し、
	//カーソルを非表示にする
	println!("\x1b[J\x1b[H\x1b[?25l");
	{
		let maze = Arc::clone(&maze);

		let _ = thread::spawn(move || loop {
			thread::sleep(Duration::from_millis(1000 / 60));
			let maze = maze.lock().unwrap();

			print!("\x1b[J\x1b[0;0H");
			println!("{}", maze);

			if maze.is_goal() {
				println!("あなたの勝ちです!");
			}
		});
	}

	let g = Getch::new();
	loop {
		match g.getch() {
			Ok(Key::Char('a')) => {
				let mut maze = maze.lock().unwrap();
				maze.move_left();
				println!("{}", maze);
			}
			Ok(Key::Char('d')) => {
				let mut maze = maze.lock().unwrap();
				maze.move_right();
				println!("{}", maze);
			}
			Ok(Key::Char('w')) => {
				let mut maze = maze.lock().unwrap();
				maze.move_up();
				println!("{}", maze);
			}
			Ok(Key::Char('s')) => {
				let mut maze = maze.lock().unwrap();
				maze.move_down();
				println!("{}", maze);
			}
			Ok(Key::Esc) => break,
			Ok(_) => (),
			Err(e) => {
				println!("{}", e);
				break;
			}
		}
	}

	/*
	'game: loop {
		if maze.player == (maze.width - 2, maze.height - 2) {
			println!("あなたの勝ちです!");
			break;
		}

		// 現在押されているキーのリストを取得
		let keys: Vec<Keycode> = device_state.get_keys();

		// 離されたかの判定（前回は押されていたが、今回は押されていない）
		for key in &previous_keys {
			if !keys.contains(key) {
				if key == &Keycode::Escape {
					break 'game;
				}

				if key == &Keycode::A {
					maze.move_left();
				}
				if key == &Keycode::D {
					maze.move_right();
				}
				if key == &Keycode::W {
					maze.move_up();
				}
				if key == &Keycode::S {
					maze.move_down();
				}
			}
		}

		previous_keys = keys;
		print!("\x1b[J\x1b[0;0H");
		println!("{}", maze);
		thread::sleep(Duration::from_millis(1000 / 60));
	}
	*/

	println!("\x1b[?25h");
}
