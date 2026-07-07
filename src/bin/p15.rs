// p15. 한글 바이트 확인하기
//
// 입력 문자열의 각 byte를 출력해라.
//
// 예시 입력:
// 가
//
// 출력은 보통 UTF-8 3바이트가 나와야 한다.
//
// 연습 포인트:
// - 한글 한 글자는 char 1개지만 byte는 3개다.

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: p14처럼 byte를 출력하고, char 개수와 비교해봐라.
    for c in input.trim().bytes() {
        print!("{c} "); 
    }
    println!("{} {}",input.trim().bytes().collect::<Vec<u8>>().len(), input.trim().chars().count()); 
}

