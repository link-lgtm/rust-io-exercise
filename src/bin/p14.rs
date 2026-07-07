// p14. 각 바이트 출력하기
//
// 입력 문자열의 바이트 값을 출력해라.
//
// 예시 입력:
// ABC
//
// 예시 출력:
// 65 66 67
//
// 연습 포인트:
// - bytes()
// - 공백으로 구분해서 출력하기

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: input.trim().bytes()를 순회해서 byte 값을 출력해라.
    for mut c in input.trim().bytes() {
        println!("{}", c); 
    }
}

