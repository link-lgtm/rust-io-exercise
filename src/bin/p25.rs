#![allow(unused)]

// p25. String에 char 추가하기
//
// 입력 문자열의 첫 글자만 뽑아서 새 String에 추가하고 출력해라.
//
// 예시 입력:
// rust
//
// 예시 출력:
// r
//
// 연습 포인트:
// - String::new()
// - push(char)

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    let mut result = String::new();

    if let Some(x) = input.trim().chars().next() {
        result.push(x); 
    }
    println!("result : {}",result); 
    // TODO: 첫 글자가 있으면 result.push(c)로 추가하고 출력해라.
}
