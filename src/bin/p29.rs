#![allow(unused)]

// p29. 2048용 입력 함수 만들기
//
// read_direction() -> Option<char> 함수를 만들어라.
//
// 규칙:
// w/a/s/d 또는 W/A/S/D면 Some('W'), Some('A'), Some('S'), Some('D')
// 그 외면 None
// 빈 입력도 None
//
// 예시 입력:
// s
//
// 예시 출력:
// Some('S')
//
// 연습 포인트:
// - Option
// - match
// - to_ascii_uppercase()

use std::io;

fn read_direction() -> Option<char> {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: 첫 글자를 대문자로 바꾼 뒤 W/A/S/D면 Some(c), 아니면 None을 반환해라.
    None
}

fn main() {
    let direction = read_direction();

    // TODO: direction을 Debug 포맷으로 출력해라.
}
