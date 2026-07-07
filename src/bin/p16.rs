// p16. 문자열을 Vec<char>로 바꾸기
//
// 입력 문자열을 Vec<char>로 바꾼 뒤, 뒤집어서 출력해라.
//
// 예시 입력:
// abcd
//
// 예시 출력:
// dcba
//
// 연습 포인트:
// - collect::<Vec<char>>()
// - reverse()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: Vec<char>로 collect하고 reverse한 뒤 다시 출력해라.
    let mut vc : String = input.trim().chars().rev().collect();
    println!("{}",vc); 
}

