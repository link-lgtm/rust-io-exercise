// p04. 빈 입력 처리하기
//
// 입력이 비어 있거나 공백뿐이면 EMPTY를 출력하고, 아니면 첫 글자를 출력해라.
//
// 예시 입력:
//
//
// 예시 출력:
// EMPTY
//
// 연습 포인트:
// - trim().is_empty()
// - if let
// - match

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: trim 결과가 비었는지 확인한 뒤 첫 글자를 출력해라.
    let mut trimmed = input.trim(); 
    if trimmed.is_empty() {
        println!("EMPTY"); 
    } else { 
        let first_letter = trimmed.chars().next().unwrap(); 
        println!("{}", first_letter); 
    }
}

