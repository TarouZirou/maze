mod maze;
use maze::Maze;

use getch_rs::{Getch, Key};
use std::env;
use std::sync::{Arc, Mutex};
use std::{thread, time::Duration};

fn main() {
	let args: Vec<String> = env::args().collect();

	if args.contains(&String::from("-v")) {
		println!("{}: {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
		return;
	}

	let width: usize;
	let height: usize;
	if args.len() >= 3 {
		let arg_width = args[1].parse();
		let arg_height = args[2].parse();
		match arg_width {
			Ok(w) => width = w,
			Err(_) => width = 21,
		}
		match arg_height {
			Ok(h) => height = h,
			Err(_) => height = 21,
		}
	} else {
		width = 21;
		height = 21;
	}

	// 迷路の生成
	// Arcで複数スレッドからアクセスできるようにし、
	// Mutexで排他制御を行う
	let maze = Arc::new(Mutex::new(Maze::new(width, height).init()));

	// 画面をクリアし、
	//カーソルを一番左上へ移動し、
	//カーソルを非表示にする
	println!("\x1b[J\x1b[H\x1b[?25l");
	{
		let maze = Arc::clone(&maze);

		let _ = thread::spawn(move || loop {
			// なぜthread::sleepが最初なのかというと、画面のちらつきをなくすため
			thread::sleep(Duration::from_millis(1000 / 60));
			let maze = maze.lock().unwrap();

			// 画面をクリアし、
			// カーソルを一番左上へ移動し、
			// 迷路の描画を行う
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
				if maze.is_goal() {
					continue;
				}
				maze.move_left();
				print!("\x1b[J\x1b[0;0H");
				println!("{}", maze);
			}
			Ok(Key::Char('d')) => {
				let mut maze = maze.lock().unwrap();
				if maze.is_goal() {
					continue;
				}
				maze.move_right();
				print!("\x1b[J\x1b[0;0H");
				println!("{}", maze);
			}
			Ok(Key::Char('w')) => {
				let mut maze = maze.lock().unwrap();
				if maze.is_goal() {
					continue;
				}
				maze.move_up();
				print!("\x1b[J\x1b[0;0H");
				println!("{}", maze);
			}
			Ok(Key::Char('s')) => {
				let mut maze = maze.lock().unwrap();
				if maze.is_goal() {
					continue;
				}
				maze.move_down();
				print!("\x1b[J\x1b[0;0H");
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
	println!("\x1b[?25h");
}
