// p05. wasd 입력 받기
//
// 한 글자를 입력받아서 방향을 출력해라.
//
// 규칙:
// w -> UP
// a -> LEFT
// s -> DOWN
// d -> RIGHT
// 그 외 -> INVALID
//
// 연습 포인트:
// - chars().next()
// - match

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: 첫 글자를 match해서 방향을 출력해라.   

    let dir = match input.chars().next() {
        Some(v) => {
            match v {
                'w' => "UP", 
                'a' => "LEFT", 
                's' => "DOWN", 
                'd' => "RIGHT", 
                _ => "INVALID", 
            }
        }
        _ => "INVALID", 
    }; 
    println!("{}",dir); 
}

