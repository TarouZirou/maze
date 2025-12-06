mod maze;
use maze::Maze;

use device_query::{DeviceQuery, DeviceState, Keycode};
use std::{thread, time::Duration};

//キー入力に関するテスト
#[test]
fn key_test() {
	let device = DeviceState::new();

	let mut previous_keys: Vec<Keycode> = vec![];

	// メインループ
	loop {
		// 現在押されているキーのリストを取得
		let keys: Vec<Keycode> = device.get_keys();

		// 1. 押されているかの判定
		if keys.contains(&Keycode::A) {
			println!("Aキーが押されています");
		}
		if keys.contains(&Keycode::D) {
			println!("Dキーが押されています");
		}
		if keys.contains(&Keycode::W) {
			println!("Wキーが押されています");
		}
		if keys.contains(&Keycode::S) {
			println!("Sキーが押されています");
		}

		// 2. 離されたかの判定（前回は押されていたが、今回は押されていない）
		for key in &previous_keys {
			if !keys.contains(key) {
				println!("{:?} キーが離されました", key);
			}
		}

		previous_keys = keys;

		thread::sleep(Duration::from_millis(1000 / 60));
	}
}

fn main() {
	let device_state = DeviceState::new();
	// キーが話されたかどうかの変化を記憶するための配列
	let mut previous_keys: Vec<Keycode> = vec![];

	let mut maze = Maze::new(21, 21).init();

	// 画面をクリアし、
	//カーソルを一番左上へ移動し、
	//カーソルを非表示にする
	println!("\x1b[J\x1b[H\x1b[?25l");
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

	println!("\x1b[?25h");
}
