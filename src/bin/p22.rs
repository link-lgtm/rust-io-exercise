// p22. 접두사/접미사 확인하기
//
// 입력 문자열이 http:// 또는 https://로 시작하면 URL, 아니면 NOT URL.
//
// 예시 입력:
// https://example.com
//
// 예시 출력:
// URL
//
// 연습 포인트:
// - starts_with()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: starts_with("http://") 또는 starts_with("https://")를 검사해라.

    let mut url = match input.starts_with("http://") || input.starts_with("https://") {
        true => {"URL"},
        false => {"Not URL"}, 
    }; 
    println!("{}",url); 
}

