// p03. 첫 글자 출력하기
//
// 입력 문자열의 첫 번째 문자를 출력해라.
//
// 예시 입력:
// rust
//
// 예시 출력:
// r
//
// 연습 포인트:
// - chars()
// - next()
// - Option<char>

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: input.trim().chars().next()로 첫 글자를 꺼내라.
    let mut first_letters = input.trim().chars(); 
    println!("{}",first_letters.next().unwrap()); 
}

