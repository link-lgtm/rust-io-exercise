// p01. 한 줄 그대로 출력하기
//
// 입력 한 줄을 받아서 그대로 출력해라.
//
// 예시 입력:
// hello rust
//
// 예시 출력:
// hello rust
//
// 연습 포인트:
// - String::new()
// - std::io::stdin().read_line(&mut input)

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: input을 그대로 출력해라.
    println!("{}",input); 
}

