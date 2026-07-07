#![allow(unused)]

// p12. 문자열 길이 비교하기: bytes vs chars
//
// 입력 문자열에 대해 byte 길이와 char 개수를 출력해라.
//
// 예시 입력:
// 가나다
//
// 예시 출력:
// bytes: 9
// chars: 3
//
// 연습 포인트:
// - s.len()은 byte 길이
// - s.chars().count()는 문자 개수

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    let s = input.trim();

    println!("s bytes : {} char len : {}",s.len(),s.chars().count()); 
    // TODO: s의 byte 길이와 char 개수를 각각 출력해라.
}
