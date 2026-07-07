// p11. 여러 정수 중 파싱 실패 감지하기
//
// 한 줄에 토큰 여러 개가 들어온다.
// 전부 정수면 합을 출력하고, 하나라도 정수가 아니면 INVALID를 출력해라.
//
// 예시 입력:
// 1 2 hello 4
//
// 예시 출력:
// INVALID
//
// 연습 포인트:
// - parse::<i32>()
// - Result 누적 처리

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: 토큰을 하나씩 파싱하면서 실패하면 INVALID를 출력해라.
    let sum = input.split_whitespace()
    .map(|s| s.parse::<i32>())
    .collect::<Result<Vec<i32>, _>>();
    match sum {
        Ok(s) => {println!("{}",s.iter().sum::<i32>());}, 
        _ => {println!("INVALID");},
    }
}

