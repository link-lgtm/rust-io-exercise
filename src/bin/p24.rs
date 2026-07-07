#![allow(unused)]

// p24. String에 문자열 추가하기
//
// 처음에 빈 String을 만들고, 입력받은 단어 3개를 차례대로 붙여서 출력해라.
//
// 예시 입력:
// ab
// cd
// ef
//
// 예시 출력:
// abcdef
//
// 연습 포인트:
// - String::new()
// - push_str()
// - read_line 반복

use std::io;

fn main() {
    let mut result = String::new();

    // TODO: read_line을 3번 반복해서 각 줄의 trim 결과를 result에 push_str해라.
    // TODO: 마지막에 result를 출력해라.

    for i in 0..3 {
        let mut new_line = String::new(); 
        io::stdin().read_line(&mut new_line).expect("Read Line Failed"); 
        result.push_str(&new_line.trim()); 
    }
    println!("{}",result); 
}
