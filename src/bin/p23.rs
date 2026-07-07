// p23. 문자열 치환하기
//
// 입력 문자열에서 모든 "bad"를 "good"으로 바꿔 출력해라.
//
// 예시 입력:
// bad apple is bad
//
// 예시 출력:
// good apple is good
//
// 연습 포인트:
// - replace()

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");
    println!("{}",input.trim().replace("bad","good")); 
    // TODO: replace("bad", "good")을 이용해라.
}

