// p02. 앞뒤 공백 제거하기
//
// 입력 한 줄을 받아서 앞뒤 공백을 제거하고 출력해라.
//
// 예시 입력:
//    hello rust
//
// 예시 출력:
// hello rust
//
// 연습 포인트:
// - trim()
// - trim()은 String이 아니라 &str을 반환한다.

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");

    // TODO: input.trim()을 이용해서 출력해라.
    println!("{}",input.trim()); 
}

