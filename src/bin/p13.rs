// p13. 각 문자 한 줄씩 출력하기
//
// 입력 문자열의 문자를 하나씩 출력해라.
//
// 예시 입력:
// rust
//
// 예시 출력:
// r
// u
// s
// t
//
// 연습 포인트:
// - for c in s.trim().chars()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: chars()로 순회하면서 문자 하나마다 한 줄씩 출력해라.
    for c in input.trim().bytes() {
        println!("{}",c); 
    }
    println!("{}",input); 
}

