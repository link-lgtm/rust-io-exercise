// p10. 여러 정수 합 구하기
//
// 한 줄에 정수 여러 개가 들어온다. 전부 더해라.
//
// 예시 입력:
// 1 2 3 4 5
//
// 예시 출력:
// 15
//
// 연습 포인트:
// - iterator
// - map
// - sum

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: split_whitespace, parse, sum을 조합해라.
    let v = input.split_whitespace()
    .map(|s| s.parse::<i32>().unwrap()).sum::<i32>(); 

    println!("Sum is {}",v); 
}

