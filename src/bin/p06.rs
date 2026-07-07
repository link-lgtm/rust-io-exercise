// p06. 대소문자 둘 다 처리하기
//
// w, W 둘 다 UP으로 처리해라.
//
// 예시 입력:
// A
//
// 예시 출력:
// LEFT
//
// 연습 포인트:
// - to_ascii_uppercase()
// - match

use std::io;

fn main() {
    let mut input = String::new();
    // io::stdin().read_line(&mut input).expect("failed to read line");

    io::stdin().read_line(&mut input).expect("failed to read line."); 
    // TODO: 첫 글자를 대문자로 바꾼 뒤 W/A/S/D를 match해라.
    if let Some(mut first_word) = input.trim().chars().next() {
        first_word = first_word.to_ascii_lowercase(); 
        match first_word {
            'w' => {println!("wwwwwww");},
            'a' => {println!("aaasaaaa");}, 
            's' => {println!("sssssssss");}, 
            'd' => {println!("dddddddd");}, 
            _ => {println!("invalid");}, 
        }
    } else {
        println!("any word"); 
    }
}

