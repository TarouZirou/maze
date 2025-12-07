mod maze;
use maze::Maze;

use getch_rs::{Getch, Key};
use std::sync::{Arc, Mutex};
use std::{thread, time::Duration};

fn main() {
	// 迷路の生成
	// Arcで複数スレッドからアクセスできるようにし、
	// Mutexで排他制御を行う
	let maze = Arc::new(Mutex::new(Maze::new(21, 21).init()));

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
				maze.move_left();
				print!("\x1b[J\x1b[0;0H");
				println!("{}", maze);
			}
			Ok(Key::Char('d')) => {
				let mut maze = maze.lock().unwrap();
				maze.move_right();
				print!("\x1b[J\x1b[0;0H");
				println!("{}", maze);
			}
			Ok(Key::Char('w')) => {
				let mut maze = maze.lock().unwrap();
				maze.move_up();
				print!("\x1b[J\x1b[0;0H");
				println!("{}", maze);
			}
			Ok(Key::Char('s')) => {
				let mut maze = maze.lock().unwrap();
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
