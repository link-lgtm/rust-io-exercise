// p18. 단어 개수 세기
//
// 한 줄에서 단어 개수를 세어라.
//
// 예시 입력:
// hello   rust  world
//
// 예시 출력:
// 3
//
// 연습 포인트:
// - split_whitespace()
// - count()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    println!("{}",input.trim().split_whitespace().count()); 
    // TODO: split_whitespace().count()를 이용해라.
}

