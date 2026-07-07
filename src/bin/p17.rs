// p17. 한글 포함 문자열 뒤집기
//
// 한글이 섞인 문자열을 문자 단위로 뒤집어라.
//
// 예시 입력:
// 가나ab
//
// 예시 출력:
// ba나가
//
// 연습 포인트:
// - byte 단위가 아니라 char 단위로 뒤집기

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: chars() 기준으로 뒤집어서 출력해라.
    println!("{}",input.trim().chars().rev().collect::<String>()); 
}

